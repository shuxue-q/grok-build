<!-- FORK-CUSTOM-START -->

**Fork:** [shuxue-q/grok-build](https://github.com/shuxue-q/grok-build) publishes its own releases and tracks [xai-org/grok-build](https://github.com/xai-org/grok-build). The upstream README continues below this block.

## Install

macOS, Linux, or Git Bash:

```sh
curl -fsSL https://raw.githubusercontent.com/shuxue-q/grok-build/main/install.sh | bash
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/shuxue-q/grok-build/main/install.ps1 | iex
```

## Official Grok subscription

`grok login` works out of the box. The default model is `grok-4.6`. Built-in third-party providers are extra catalog entries and do not replace that login.

## Built-in providers

Use `/provider` to choose a provider and enter its API key. On the login screen, press `p` to open the same editor. The key is masked during entry and saved in the user configuration. Open `/model` to select a model with configured credentials. You can also export an API key or set `api_key` in `~/.grok/config.toml`. The first non-empty env var in the list wins. Preset ids are the names you pass to `grok -m`, `/model`, and `[models] default`. The value after the arrow is the model id sent to the API.

`glm`, `kimi`, and `qwen` are aliases of `glm-cn`, `kimi-cn`, and `qwen-cn`. `step` is an alias of `stepfun`. Presets look up the canonical id, so `[model_providers.glm]` does not override the `glm-cn` preset. Set `[model_providers.glm-cn]` or the env var. Kimi coding presets send `User-Agent: KimiCLI/1.0`.

| Provider | Alias | base_url | Env vars (first set wins) | Presets (id → API model) |
| --- | --- | --- | --- | --- |
| `deepseek` | | `https://api.deepseek.com/v1` | `DEEPSEEK_API_KEY` | `deepseek-chat` → `deepseek-chat`, `deepseek-reasoner` → `deepseek-reasoner` |
| `glm-cn` | `glm` | `https://open.bigmodel.cn/api/paas/v4` | `GLM_CN_API_KEY`, `ZHIPU_API_KEY`, `BIGMODEL_API_KEY`, `GLM_API_KEY` | `glm-cn` → `glm-5` |
| `glm-coding-cn` | | `https://open.bigmodel.cn/api/coding/paas/v4` | `GLM_CODING_CN_API_KEY`, `GLM_CODING_API_KEY`, `ZHIPU_CODING_API_KEY`, `ZHIPU_API_KEY`, `GLM_API_KEY` | `glm-coding-cn` → `glm-5`, `glm-4.7-coding-cn` → `glm-4.7` |
| `glm-intl` | | `https://api.z.ai/api/paas/v4` | `GLM_INTL_API_KEY`, `ZAI_API_KEY`, `GLM_API_KEY` | `glm-intl` → `glm-5` |
| `glm-coding-intl` | | `https://api.z.ai/api/coding/paas/v4` | `GLM_CODING_INTL_API_KEY`, `ZAI_CODING_API_KEY`, `ZAI_API_KEY`, `GLM_API_KEY` | `glm-coding-intl` → `glm-5`, `glm-4.7-coding-intl` → `glm-4.7` |
| `kimi-cn` | `kimi` | `https://api.moonshot.cn/v1` | `KIMI_CN_API_KEY`, `MOONSHOT_CN_API_KEY`, `MOONSHOT_API_KEY`, `KIMI_API_KEY` | `kimi-cn` → `kimi-k2.5` |
| `kimi-coding-cn` | | `https://api.kimi.com/coding/v1` | `KIMI_CODING_CN_API_KEY`, `KIMI_CODING_API_KEY`, `KIMI_CODE_API_KEY`, `KIMI_API_KEY` | `kimi-coding-cn` → `kimi-for-coding`, `kimi-k2.5-coding-cn` → `kimi-k2.5` |
| `kimi-intl` | | `https://api.moonshot.ai/v1` | `KIMI_INTL_API_KEY`, `MOONSHOT_INTL_API_KEY`, `MOONSHOT_API_KEY`, `KIMI_API_KEY` | `kimi-intl` → `kimi-k2.5` |
| `kimi-coding-intl` | | `https://api.kimi.ai/coding/v1` | `KIMI_CODING_INTL_API_KEY`, `KIMI_CODING_API_KEY`, `KIMI_CODE_API_KEY`, `KIMI_API_KEY` | `kimi-coding-intl` → `kimi-for-coding`, `kimi-k2.5-coding-intl` → `kimi-k2.5` |
| `qwen-cn` | `qwen` | `https://dashscope.aliyuncs.com/compatible-mode/v1` | `QWEN_CN_API_KEY`, `DASHSCOPE_API_KEY`, `QWEN_API_KEY` | `qwen-cn` → `qwen3-coder-plus`, `qwen-max-cn` → `qwen3-max` |
| `qwen-coding-cn` | | `https://coding.dashscope.aliyuncs.com/v1` | `QWEN_CODING_CN_API_KEY`, `DASHSCOPE_CODING_API_KEY`, `DASHSCOPE_API_KEY`, `QWEN_API_KEY` | `qwen-coding-cn` → `qwen3-coder-plus`, `qwen3.5-plus-coding-cn` → `qwen3.5-plus` |
| `qwen-intl` | | `https://dashscope-intl.aliyuncs.com/compatible-mode/v1` | `QWEN_INTL_API_KEY`, `DASHSCOPE_INTL_API_KEY`, `DASHSCOPE_API_KEY`, `QWEN_API_KEY` | `qwen-intl` → `qwen3-coder-plus`, `qwen-max-intl` → `qwen3-max` |
| `qwen-coding-intl` | | `https://coding-intl.dashscope.aliyuncs.com/v1` | `QWEN_CODING_INTL_API_KEY`, `DASHSCOPE_CODING_INTL_API_KEY`, `DASHSCOPE_INTL_API_KEY`, `DASHSCOPE_API_KEY`, `QWEN_API_KEY` | `qwen-coding-intl` → `qwen3-coder-plus`, `qwen3.5-plus-coding-intl` → `qwen3.5-plus` |
| `stepfun` | `step` | `https://co.air-outer.com/v1` | `STEPFUN_API_KEY`, `STEP_API_KEY` | `step-5` → `step-5` |

```sh
export DEEPSEEK_API_KEY=sk-...
grok -m deepseek-chat
```

```toml
# ~/.grok/config.toml
# Delete [models] to keep grok-4.6 after `grok login`.

[models]
default = "deepseek-chat"

# Optional. base_url and env_key already come from the built-in provider.
# A non-empty api_key replaces the environment variable.
[model_providers.deepseek]
api_key = "sk-..."
```

## Updates and upstream sync

`grok update` downloads GitHub Releases from `shuxue-q/grok-build`. Asset names:

- Unix: `grok-<version>-<platform>.gz` (raw binary) and `grok-<version>-<platform>.tar.gz` (member `grok`)
- Windows: `grok-<version>-windows-x86_64.exe.gz` and `grok-<version>-windows-x86_64.zip` (member `grok.exe`)
- `SHA256SUMS` covers every `grok-*` asset

`<platform>` is `macos-aarch64`, `macos-x86_64`, `linux-x86_64`, `linux-aarch64`, or `windows-x86_64`.

[Sync Upstream](.github/workflows/sync-upstream.yml) runs daily at 02:00 UTC. A clean merge of `xai-org/grok-build` `main` is pushed to this fork's `main`. On conflicts, `main` stays as it is and the workflow opens `sync/upstream-<sha>` for manual resolution.

<!-- FORK-CUSTOM-END -->

<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://media.x.ai/v1/website/spacexai-symbol-white-transparent-0c31957f.png">
    <source media="(prefers-color-scheme: light)" srcset="https://media.x.ai/v1/website/spacexai-symbol-black-transparent-6435cf42.png">
    <img alt="SpaceXAI logo" src="https://media.x.ai/v1/website/spacexai-symbol-black-transparent-6435cf42.png" width="96">
  </picture>
  <br>
  Grok Build (<code>grok</code>)
</h1>

**Grok Build** is SpaceXAI's terminal-based AI coding agent. It runs as a
full-screen TUI that understands your codebase, edits files, executes shell
commands, searches the web, and manages long-running tasks — interactively,
headlessly for scripting/CI, or embedded in editors via the Agent Client
Protocol (ACP).

[Installing the released binary](#installing-the-released-binary) ·
[Building from source](#building-from-source) ·
[Documentation](#documentation) ·
[Repository layout](#repository-layout) ·
[Development](#development) ·
[Contributing](#contributing) ·
[License](#license)

![Grok Build TUI](https://media.x.ai/v1/website/universe-tui-screenshot-6f7a0837.png)

**Learn more about Grok Build at [x.ai/cli](https://x.ai/cli)**

This repository contains the Rust source for the `grok` CLI/TUI and its agent
runtime. It is synced periodically from the SpaceXAI monorepo.

A small `SOURCE_REV` file at the root records the full monorepo commit SHA
for the version of the code present in this tree.

</div>

---

## Installing the released binary

Prebuilt binaries are published for macOS, Linux, and Windows:

```sh
curl -fsSL https://x.ai/cli/install.sh | bash   # macOS / Linux / Git Bash
irm https://x.ai/cli/install.ps1 | iex          # Windows PowerShell
grok --version
```

See the [changelog](https://x.ai/build/changelog) for the latest fixes,
features, and improvements in each release.

## Building from source

Requirements:

- **Rust** — the toolchain is pinned by [`rust-toolchain.toml`](rust-toolchain.toml);
  `rustup` installs it automatically on first build.
- **[DotSlash](https://dotslash-cli.com)** — required so hermetic tools under
  [`bin/`](bin/) (notably [`bin/protoc`](bin/protoc)) can download and run.
  Install it and ensure `dotslash` is on your `PATH` **before** building:

  ```sh
  cargo install dotslash
  # or: prebuilt packages — https://dotslash-cli.com/docs/installation/
  /usr/bin/env dotslash --help   # sanity check
  ```

- **protoc** — proto codegen resolves [`bin/protoc`](bin/protoc) via DotSlash,
  or falls back to a `protoc` on `PATH` / `$PROTOC`.
- macOS and Linux are supported build hosts; Windows builds are best-effort
  and not currently tested from this tree.

```sh
cargo run -p xai-grok-pager-bin              # build + launch the TUI
cargo build -p xai-grok-pager-bin --release  # release binary: target/release/xai-grok-pager
cargo check -p xai-grok-pager-bin            # fast validation
```

The binary artifact is named `xai-grok-pager`; official installs ship it as
`grok`. On first launch it opens your browser to authenticate — see the
[authentication guide](crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md).

## Documentation

Full online documentation is available at
[docs.x.ai/build/overview](https://docs.x.ai/build/overview).

The user guide ships with the pager crate:
[`crates/codegen/xai-grok-pager/docs/user-guide/`](crates/codegen/xai-grok-pager/docs/user-guide/)
— getting started, keyboard shortcuts, slash commands, configuration, theming,
MCP servers, skills, plugins, hooks, headless mode, sandboxing, and more.

## Repository layout

| Path | Contents |
|------|----------|
| `crates/codegen/xai-grok-pager-bin` | Composition-root package; builds the `xai-grok-pager` binary |
| `crates/codegen/xai-grok-pager` | The TUI: scrollback, prompt, modals, rendering |
| `crates/codegen/xai-grok-shell` | Agent runtime + leader/stdio/headless entry points |
| `crates/codegen/xai-grok-tools` | Tool implementations (terminal, file edit, search, ...) |
| `crates/codegen/xai-grok-workspace` | Host filesystem, VCS, execution, checkpoints |
| `crates/codegen/...` | The rest of the CLI crate closure (config, MCP, markdown, sandbox, ...) |
| `crates/common/`, `crates/build/`, `prod/mc/` | Small shared leaf crates pulled in by the closure |
| `third_party/` | Vendored upstream source (Mermaid diagram stack) — see below |

> [!IMPORTANT]
> The root `Cargo.toml` (workspace members, dependency versions, lints,
> profiles) is **generated** — treat it as read-only. Prefer editing per-crate
> `Cargo.toml` files.

## Development

```sh
cargo check -p <crate>        # always target specific crates; full-workspace builds are slow
cargo test -p xai-grok-config # per-crate tests
cargo clippy -p <crate>       # lint config: clippy.toml at the repo root
cargo fmt --all               # rustfmt.toml at the repo root
```

## Contributing

> [!NOTE]
> External contributions are not accepted. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

First-party code in this repository is licensed under the **Apache License,
Version 2.0** — see [`LICENSE`](LICENSE).

Third-party and vendored code remains under its original licenses. See:

- [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES) — crates.io / git dependencies,
  bundled UI themes, and **in-tree source ports** (including openai/codex and
  sst/opencode tool implementations)
- [`crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md`](crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md)
  — crate-local notice for the codex and opencode ports (license texts +
  Apache §4(b) change notice)
- [`third_party/NOTICE`](third_party/NOTICE) — vendored Mermaid-stack index
