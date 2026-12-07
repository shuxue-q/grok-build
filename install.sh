#!/usr/bin/env bash
# Install grok from GitHub Releases (shuxue-q/grok-build by default).
# macOS, Linux, and Git Bash / MSYS2 / Cygwin. Bash 3.2 compatible.
set -euo pipefail

REPO="${GROK_GITHUB_REPO:-shuxue-q/grok-build}"
CHANNEL="${GROK_CHANNEL:-stable}"
if [[ -z "${HOME:-}" && -z "${GROK_HOME:-}" ]]; then
  echo "HOME is not set; set HOME or GROK_HOME." >&2
  exit 1
fi
GROK_HOME="${GROK_HOME:-$HOME/.grok}"
BIN_DIR="${GROK_BIN_DIR:-$GROK_HOME/bin}"
LOCAL_BIN="${GROK_LOCAL_BIN_DIR:-${HOME:-}/.local/bin}"
SKIP_LOCAL="${GROK_SKIP_LOCAL_BIN:-0}"
DOWNLOAD_DIR="$GROK_HOME/downloads"

REQ_VERSION=""
if [[ $# -gt 0 && -n "${1:-}" ]]; then
  REQ_VERSION="$1"
elif [[ -n "${GROK_VERSION:-}" ]]; then
  REQ_VERSION="$GROK_VERSION"
fi

WORKDIR=""
tmp_links=()
cleanup() {
  if [[ -n "$WORKDIR" ]]; then
    rm -rf "$WORKDIR"
  fi
  local link
  for link in ${tmp_links[@]+"${tmp_links[@]}"}; do
    rm -f "$link"
  done
}
trap cleanup EXIT

die() {
  echo "Error: $*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "required command not found: $1"
}

detect_platform() {
  local uname_s uname_m os arch arm
  uname_s="$(uname -s)"
  uname_m="$(uname -m)"
  case "$uname_s" in
    Darwin) os="macos" ;;
    Linux) os="linux" ;;
    MINGW*|MSYS*|CYGWIN*) os="windows" ;;
    *) die "unsupported OS: $uname_s" ;;
  esac
  case "$uname_m" in
    x86_64|amd64) arch="x86_64" ;;
    aarch64|arm64) arch="aarch64" ;;
    *) die "unsupported architecture: $uname_m" ;;
  esac
  if [[ "$os" == "macos" && "$arch" == "x86_64" ]]; then
    arm="$(sysctl -n hw.optional.arm64 2>/dev/null || true)"
    if [[ "$arm" == "1" ]]; then
      arch="aarch64"
    fi
  fi
  if [[ "$os" == "windows" ]]; then
    if [[ "$arch" != "x86_64" ]]; then
      echo "Note: no native windows-${arch} release asset; installing windows-x86_64." >&2
    fi
    arch="x86_64"
  fi
  OS_NAME="$os"
  PLATFORM="${os}-${arch}"
}

strip_v() {
  local value="$1"
  case "$value" in
    v*|V*) value="${value#?}" ;;
  esac
  printf '%s' "$value"
}

valid_semver() {
  [[ "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$ ]]
}

resolve_version() {
  local body_file="$1"
  local channel="$2"
  if command -v python3 >/dev/null 2>&1; then
    python3 - "$channel" "$body_file" <<'PY'
import json, sys
channel, path = sys.argv[1], sys.argv[2]
with open(path, "r", encoding="utf-8") as handle:
    data = json.load(handle)

def strip_tag(tag):
    tag = (tag or "").strip()
    if tag[:1] in ("v", "V"):
        tag = tag[1:]
    return tag

def semver_key(version):
    core = version.split("+", 1)[0]
    if "-" in core:
        core, pre = core.split("-", 1)
    else:
        pre = ""
    nums = tuple(int(part) for part in core.split("."))
    if len(nums) != 3:
        return None
    if not pre:
        return (nums, 1, ())
    idents = []
    for ident in pre.split("."):
        if not ident:
            return None
        if ident.isdigit() and (ident == "0" or not ident.startswith("0")):
            idents.append((0, int(ident)))
        else:
            idents.append((1, ident))
    return (nums, 0, tuple(idents))

def consider(tag, draft):
    if draft:
        return None
    version = strip_tag(tag)
    key = semver_key(version)
    if key is None:
        return None
    return key, version

if isinstance(data, dict):
    picked = consider(data.get("tag_name"), bool(data.get("draft")))
    if picked is None:
        sys.stderr.write("latest release is missing or not a valid semver\n")
        sys.exit(1)
    print(picked[1])
    sys.exit(0)

best = None
for rel in data:
    if not isinstance(rel, dict):
        continue
    picked = consider(rel.get("tag_name"), bool(rel.get("draft")))
    if picked is None:
        continue
    if best is None or picked[0] > best[0]:
        best = picked
if best is None:
    sys.stderr.write("no non-draft semver releases\n")
    sys.exit(1)
print(best[1])
PY
    return
  fi
  if command -v perl >/dev/null 2>&1; then
    perl -MJSON::PP - "$channel" "$body_file" <<'PL'
use strict;
use warnings;
my ($channel, $path) = @ARGV;
open my $fh, "<", $path or die "open $path: $!";
local $/;
my $data = JSON::PP->new->decode(<$fh>);
close $fh;

sub strip_tag {
    my ($tag) = @_;
    $tag = defined $tag ? $tag : "";
    $tag =~ s/^\s+|\s+$//g;
    $tag =~ s/^[vV]//;
    return $tag;
}

sub semver_key {
    my ($version) = @_;
    my ($core) = split(/\+/, $version, 2);
    my $pre = "";
    if ($core =~ /-/) {
        ($core, $pre) = split(/-/, $core, 2);
    }
    my @nums = split(/\./, $core);
    return undef unless @nums == 3 && !grep { !/^\d+$/ } @nums;
    my @idents;
    if (length $pre) {
        for my $ident (split(/\./, $pre)) {
            return undef if $ident eq "";
            if ($ident =~ /^(0|[1-9]\d*)$/) {
                push @idents, [0, $ident + 0];
            } else {
                push @idents, [1, $ident];
            }
        }
    }
    return [[map { $_ + 0 } @nums], length($pre) ? 0 : 1, \@idents];
}

sub cmp_key {
    my ($a, $b) = @_;
    for my $i (0 .. 2) {
        my $cmp = $a->[0][$i] <=> $b->[0][$i];
        return $cmp if $cmp;
    }
    my $flag = $a->[1] <=> $b->[1];
    return $flag if $flag;
    my $ai = $a->[2];
    my $bi = $b->[2];
    my $n = @$ai < @$bi ? @$ai : @$bi;
    for (my $i = 0; $i < $n; $i++) {
        my ($at, $av) = @{$ai->[$i]};
        my ($bt, $bv) = @{$bi->[$i]};
        my $cmp = $at <=> $bt;
        return $cmp if $cmp;
        if ($at == 0) {
            $cmp = $av <=> $bv;
        } else {
            $cmp = $av cmp $bv;
        }
        return $cmp if $cmp;
    }
    return @$ai <=> @$bi;
}

sub consider {
    my ($tag, $draft) = @_;
    return undef if $draft;
    my $version = strip_tag($tag);
    my $key = semver_key($version);
    return undef unless defined $key;
    return [$key, $version];
}

my $best;
if (ref($data) eq "HASH") {
    $best = consider($data->{tag_name}, $data->{draft});
    die "latest release is missing or not a valid semver\n" unless $best;
} elsif (ref($data) eq "ARRAY") {
    for my $rel (@$data) {
        next unless ref($rel) eq "HASH";
        my $picked = consider($rel->{tag_name}, $rel->{draft});
        next unless $picked;
        if (!defined $best || cmp_key($picked->[0], $best->[0]) > 0) {
            $best = $picked;
        }
    }
    die "no non-draft semver releases\n" unless $best;
} else {
    die "unexpected GitHub releases JSON\n";
}
print $best->[1], "\n";
PL
    return
  fi
  if [[ "$channel" == "alpha" ]]; then
    die "python3 or perl is required to select the newest alpha release (or set GROK_VERSION)"
  fi
  local tag
  tag="$(sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$body_file" | head -n 1 || true)"
  [[ -n "$tag" ]] || die "could not read tag_name from the latest release"
  if grep -q '"draft"[[:space:]]*:[[:space:]]*true' "$body_file"; then
    die "latest release is a draft"
  fi
  strip_v "$tag"
}

sha256_file() {
  local file="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$file" | awk '{print tolower($1)}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$file" | awk '{print tolower($1)}'
  else
    die "sha256sum or shasum is required to verify SHA256SUMS"
  fi
}

verify_sha256() {
  local file="$1"
  local name="$2"
  local sums="$3"
  local expected actual
  expected="$(awk -v name="$name" '
    function is_hex64(s) {
      return length(s) == 64 && s ~ /^[0-9A-Fa-f]+$/
    }
    is_hex64($1) {
      file = $2
      sub(/^\*/, "", file)
      if (file == name) { print tolower($1); exit }
    }
  ' "$sums")"
  if [[ -z "$expected" ]]; then
    die "checksum error: SHA256SUMS does not list ${name}"
  fi
  actual="$(sha256_file "$file")"
  if [[ "$actual" != "$expected" ]]; then
    die "checksum error: SHA256 mismatch for ${name}: expected ${expected}, got ${actual}"
  fi
}

download_to() {
  local url="$1"
  local dest="$2"
  curl -fsSL --retry 3 --retry-delay 1 -A "grok-installer" -o "$dest" "$url"
}

extract_archive() {
  local archive="$1"
  local dest="$2"
  local want="$3"
  local extract found
  extract="$WORKDIR/extract"
  rm -rf "$extract"
  mkdir -p "$extract"
  case "$archive" in
    *.zip)
      if command -v unzip >/dev/null 2>&1; then
        unzip -q -o "$archive" -d "$extract"
      else
        die "unzip is required to extract ${archive}"
      fi
      ;;
    *)
      tar -xzf "$archive" -C "$extract"
      ;;
  esac
  found="$(find "$extract" -type f -name "$want" -print | head -n 1 || true)"
  [[ -n "$found" ]] || die "archive did not contain ${want}"
  cp "$found" "$dest"
}

atomic_symlink() {
  local target="$1"
  local link="$2"
  local tmp="${link}.tmp.$$"
  tmp_links+=("$tmp")
  ln -s "$target" "$tmp"
  mv -f "$tmp" "$link"
}

path_contains() {
  local needle="$1"
  local entry resolved
  [[ -d "$needle" ]] || return 1
  needle="$(cd "$needle" && pwd)"
  local IFS=':'
  for entry in ${PATH:-}; do
    [[ -n "$entry" && -d "$entry" ]] || continue
    resolved="$(cd "$entry" && pwd)"
    if [[ "$resolved" == "$needle" ]]; then
      return 0
    fi
  done
  return 1
}

update_config() {
  local file="$GROK_HOME/config.toml"
  local tmp="$WORKDIR/config.toml"
  if [[ ! -f "$file" ]]; then
    printf '[cli]\ninstaller = "internal"\n' >"$file"
    return
  fi
  awk '
    /^\[/ {
      if (in_cli && !wrote) {
        print "installer = \"internal\""
        wrote = 1
      }
      in_cli = ($0 ~ /^\[cli\][[:space:]]*(#.*)?$/)
      if (in_cli) saw_cli = 1
      print
      next
    }
    in_cli && /^[[:space:]]*installer[[:space:]]*=/ {
      print "installer = \"internal\""
      wrote = 1
      next
    }
    { print }
    END {
      if (in_cli && !wrote) print "installer = \"internal\""
      else if (!saw_cli) {
        print ""
        print "[cli]"
        print "installer = \"internal\""
      }
    }
  ' "$file" >"$tmp"
  mv -f "$tmp" "$file"
}

need_cmd curl
need_cmd uname
detect_platform

WORKDIR="$(mktemp -d)"
mkdir -p "$DOWNLOAD_DIR" "$BIN_DIR"

VERSION=""
if [[ -n "$REQ_VERSION" ]]; then
  VERSION="$(strip_v "$REQ_VERSION")"
else
  api="https://api.github.com/repos/${REPO}/releases/latest"
  if [[ "$CHANNEL" == "alpha" ]]; then
    api="https://api.github.com/repos/${REPO}/releases?per_page=20"
  fi
  body="$WORKDIR/releases.json"
  if ! curl -fsSL --retry 3 --retry-delay 1 \
    -A "grok-installer" \
    -H "Accept: application/vnd.github+json" \
    -o "$body" \
    "$api"; then
    die "No releases found in ${REPO}"
  fi
  VERSION="$(resolve_version "$body" "$CHANNEL")"
  VERSION="$(printf '%s' "$VERSION" | tr -d '[:space:]')"
fi
valid_semver "$VERSION" || die "invalid version: ${VERSION}"

if [[ -n "${GROK_RELEASE_BASE_URL:-}" ]]; then
  RELEASE_BASE="${GROK_RELEASE_BASE_URL%/}"
else
  RELEASE_BASE="https://github.com/${REPO}/releases/download/v${VERSION}"
fi

if [[ "$OS_NAME" == "windows" ]]; then
  PLAIN_NAME="grok-${VERSION}-${PLATFORM}.exe"
  PRIMARY_NAME="${PLAIN_NAME}.gz"
  FALLBACK_NAME="grok-${VERSION}-${PLATFORM}.zip"
  ARCHIVE_MEMBER="grok.exe"
else
  PLAIN_NAME="grok-${VERSION}-${PLATFORM}"
  PRIMARY_NAME="${PLAIN_NAME}.gz"
  FALLBACK_NAME="${PLAIN_NAME}.tar.gz"
  ARCHIVE_MEMBER="grok"
fi

ASSET_NAME="$PRIMARY_NAME"
ASSET_FILE="$WORKDIR/$PRIMARY_NAME"
USED_ARCHIVE=0
echo "Downloading ${PRIMARY_NAME}..."
if ! download_to "${RELEASE_BASE}/${PRIMARY_NAME}" "$ASSET_FILE"; then
  echo "  ${PRIMARY_NAME} was not found; trying ${FALLBACK_NAME}..."
  ASSET_NAME="$FALLBACK_NAME"
  ASSET_FILE="$WORKDIR/$FALLBACK_NAME"
  USED_ARCHIVE=1
  download_to "${RELEASE_BASE}/${FALLBACK_NAME}" "$ASSET_FILE" \
    || die "failed to download ${PRIMARY_NAME} or ${FALLBACK_NAME} from ${RELEASE_BASE}"
fi

SUMS="$WORKDIR/SHA256SUMS"
if download_to "${RELEASE_BASE}/SHA256SUMS" "$SUMS"; then
  verify_sha256 "$ASSET_FILE" "$ASSET_NAME" "$SUMS"
else
  rm -f "$SUMS"
  echo "  SHA256SUMS not published; continuing without a checksum."
fi

DEST="$DOWNLOAD_DIR/$PLAIN_NAME"
if [[ "$USED_ARCHIVE" -eq 0 ]]; then
  if ! gzip -dc "$ASSET_FILE" >"$DEST"; then
    rm -f "$DEST"
    die "failed to decompress ${ASSET_NAME}"
  fi
else
  extract_archive "$ASSET_FILE" "$DEST" "$ARCHIVE_MEMBER"
fi
chmod +x "$DEST"

if ! "$DEST" --version </dev/null >/dev/null 2>&1; then
  rm -f "$DEST"
  die "downloaded grok failed the --version smoke check"
fi

bin_abs="$(cd "$BIN_DIR" && pwd)"
dl_abs="$(cd "$DOWNLOAD_DIR" && pwd)"
if [[ "$(dirname "$bin_abs")" == "$(dirname "$dl_abs")" ]]; then
  link_target="../$(basename "$dl_abs")/$(basename "$DEST")"
else
  link_target="$DEST"
fi
atomic_symlink "$link_target" "$BIN_DIR/grok"
atomic_symlink "$link_target" "$BIN_DIR/agent"

if [[ "$SKIP_LOCAL" != "1" ]]; then
  if [[ -z "${HOME:-}" ]]; then
    echo "Skipping ${LOCAL_BIN}: HOME is not set." >&2
  else
    mkdir -p "$LOCAL_BIN"
    grok_link="$(cd "$BIN_DIR" && pwd)/grok"
    atomic_symlink "$grok_link" "$LOCAL_BIN/grok"
  fi
fi

update_config

echo "Installed grok ${VERSION} to ${BIN_DIR}/grok"
on_path=0
if path_contains "$BIN_DIR"; then
  on_path=1
fi
if [[ "$SKIP_LOCAL" != "1" ]] && path_contains "$LOCAL_BIN"; then
  on_path=1
fi
if [[ "$on_path" -eq 1 ]]; then
  echo "grok is on PATH. Open a new terminal if this one was already running."
elif [[ "$SKIP_LOCAL" == "1" ]]; then
  echo "${BIN_DIR} is not on PATH."
  echo "Add grok to your PATH:"
  echo "  export PATH=\"${BIN_DIR}:\$PATH\""
else
  echo "Neither ${BIN_DIR} nor ${LOCAL_BIN} is on PATH."
  echo "Add grok to your PATH:"
  echo "  export PATH=\"${BIN_DIR}:\$PATH\""
fi
