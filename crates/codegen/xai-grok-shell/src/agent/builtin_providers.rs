//! Built-in DeepSeek, GLM, Kimi, Qwen, and StepFun providers and preset models.
//!
//! These definitions stay out of `parse_model_providers` and out of
//! `default_models.json`. An empty or non-table `[model_providers]` section
//! therefore still yields an empty map, and official Grok defaults
//! (`grok-4.6`, `grok-4.5`, `cli-chat-proxy.grok.com`) are unchanged.
//! A user table such as `[model_providers.glm-coding-cn]` merges onto the
//! built-in defaults instead of replacing them.

use std::num::NonZeroU64;

use indexmap::IndexMap;

use super::config::{EnvKeys, ModelEntry, ModelInfo, context_window_choices};
use super::model_providers::{ModelProviderConfig, model_provider_auth_name};
use crate::sampling::ApiBackend;

struct BuiltinProvider {
    id: &'static str,
    base_url: &'static str,
    env_keys: &'static [&'static str],
    /// Coding-plan gateways reject a generic HTTP client User-Agent.
    user_agent: Option<&'static str>,
}

const PROVIDERS: &[BuiltinProvider] = &[
    BuiltinProvider {
        id: "deepseek",
        base_url: "https://api.deepseek.com/v1",
        env_keys: &["DEEPSEEK_API_KEY"],
        user_agent: None,
    },
    BuiltinProvider {
        id: "glm-cn",
        base_url: "https://open.bigmodel.cn/api/paas/v4",
        env_keys: &[
            "GLM_CN_API_KEY",
            "ZHIPU_API_KEY",
            "BIGMODEL_API_KEY",
            "GLM_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "glm-coding-cn",
        base_url: "https://open.bigmodel.cn/api/coding/paas/v4",
        env_keys: &[
            "GLM_CODING_CN_API_KEY",
            "GLM_CODING_API_KEY",
            "ZHIPU_CODING_API_KEY",
            "ZHIPU_API_KEY",
            "GLM_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "glm-intl",
        base_url: "https://api.z.ai/api/paas/v4",
        env_keys: &["GLM_INTL_API_KEY", "ZAI_API_KEY", "GLM_API_KEY"],
        user_agent: None,
    },
    BuiltinProvider {
        id: "glm-coding-intl",
        base_url: "https://api.z.ai/api/coding/paas/v4",
        env_keys: &[
            "GLM_CODING_INTL_API_KEY",
            "ZAI_CODING_API_KEY",
            "ZAI_API_KEY",
            "GLM_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "kimi-cn",
        base_url: "https://api.moonshot.cn/v1",
        env_keys: &[
            "KIMI_CN_API_KEY",
            "MOONSHOT_CN_API_KEY",
            "MOONSHOT_API_KEY",
            "KIMI_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "kimi-coding-cn",
        base_url: "https://api.kimi.com/coding/v1",
        env_keys: &[
            "KIMI_CODING_CN_API_KEY",
            "KIMI_CODING_API_KEY",
            "KIMI_CODE_API_KEY",
            "KIMI_API_KEY",
        ],
        user_agent: Some("KimiCLI/1.0"),
    },
    BuiltinProvider {
        id: "kimi-intl",
        base_url: "https://api.moonshot.ai/v1",
        env_keys: &[
            "KIMI_INTL_API_KEY",
            "MOONSHOT_INTL_API_KEY",
            "MOONSHOT_API_KEY",
            "KIMI_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "kimi-coding-intl",
        base_url: "https://api.kimi.ai/coding/v1",
        env_keys: &[
            "KIMI_CODING_INTL_API_KEY",
            "KIMI_CODING_API_KEY",
            "KIMI_CODE_API_KEY",
            "KIMI_API_KEY",
        ],
        user_agent: Some("KimiCLI/1.0"),
    },
    BuiltinProvider {
        id: "qwen-cn",
        base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
        env_keys: &["QWEN_CN_API_KEY", "DASHSCOPE_API_KEY", "QWEN_API_KEY"],
        user_agent: None,
    },
    BuiltinProvider {
        id: "qwen-coding-cn",
        base_url: "https://coding.dashscope.aliyuncs.com/v1",
        env_keys: &[
            "QWEN_CODING_CN_API_KEY",
            "DASHSCOPE_CODING_API_KEY",
            "DASHSCOPE_API_KEY",
            "QWEN_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "qwen-intl",
        base_url: "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
        env_keys: &[
            "QWEN_INTL_API_KEY",
            "DASHSCOPE_INTL_API_KEY",
            "DASHSCOPE_API_KEY",
            "QWEN_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "qwen-coding-intl",
        base_url: "https://coding-intl.dashscope.aliyuncs.com/v1",
        env_keys: &[
            "QWEN_CODING_INTL_API_KEY",
            "DASHSCOPE_CODING_INTL_API_KEY",
            "DASHSCOPE_INTL_API_KEY",
            "DASHSCOPE_API_KEY",
            "QWEN_API_KEY",
        ],
        user_agent: None,
    },
    BuiltinProvider {
        id: "stepfun",
        base_url: "https://co.air-outer.com/v1",
        env_keys: &["STEPFUN_API_KEY", "STEP_API_KEY"],
        user_agent: None,
    },
];

/// Short names (`glm`, `kimi`, `qwen`, `step`) for the domestic API provider.
/// Preset models look up the canonical id, so `[model_providers.glm]` does not
/// rewrite `glm-cn` presets.
const ALIASES: &[(&str, &str)] = &[
    ("glm", "glm-cn"),
    ("kimi", "kimi-cn"),
    ("qwen", "qwen-cn"),
    ("step", "stepfun"),
];

const THIRD_PARTY_HOSTS: &[&str] = &[
    "api.deepseek.com",
    "open.bigmodel.cn",
    "api.z.ai",
    "api.moonshot.cn",
    "api.moonshot.ai",
    "api.kimi.com",
    "api.kimi.ai",
    "dashscope.aliyuncs.com",
    "dashscope-intl.aliyuncs.com",
    "coding.dashscope.aliyuncs.com",
    "coding-intl.dashscope.aliyuncs.com",
    "co.air-outer.com",
];

struct PresetModel {
    key: &'static str,
    wire: &'static str,
    provider: &'static str,
    name: &'static str,
    context_window: u64,
}

const PRESETS: &[PresetModel] = &[
    PresetModel {
        key: "deepseek-chat",
        wire: "deepseek-chat",
        provider: "deepseek",
        name: "DeepSeek Chat",
        context_window: 128_000,
    },
    PresetModel {
        key: "deepseek-reasoner",
        wire: "deepseek-reasoner",
        provider: "deepseek",
        name: "DeepSeek Reasoner",
        context_window: 128_000,
    },
    PresetModel {
        key: "glm-cn",
        wire: "glm-5",
        provider: "glm-cn",
        name: "GLM-5 (CN API)",
        context_window: 200_000,
    },
    PresetModel {
        key: "glm-coding-cn",
        wire: "glm-5",
        provider: "glm-coding-cn",
        name: "GLM-5 (CN Coding Plan)",
        context_window: 200_000,
    },
    PresetModel {
        key: "glm-4.7-coding-cn",
        wire: "glm-4.7",
        provider: "glm-coding-cn",
        name: "GLM-4.7 (CN Coding Plan)",
        context_window: 200_000,
    },
    PresetModel {
        key: "glm-intl",
        wire: "glm-5",
        provider: "glm-intl",
        name: "GLM-5 (Intl API)",
        context_window: 200_000,
    },
    PresetModel {
        key: "glm-coding-intl",
        wire: "glm-5",
        provider: "glm-coding-intl",
        name: "GLM-5 (Intl Coding Plan)",
        context_window: 200_000,
    },
    PresetModel {
        key: "glm-4.7-coding-intl",
        wire: "glm-4.7",
        provider: "glm-coding-intl",
        name: "GLM-4.7 (Intl Coding Plan)",
        context_window: 200_000,
    },
    PresetModel {
        key: "kimi-cn",
        wire: "kimi-k2.5",
        provider: "kimi-cn",
        name: "Kimi K2.5 (CN API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "kimi-coding-cn",
        wire: "kimi-for-coding",
        provider: "kimi-coding-cn",
        name: "Kimi For Coding (CN Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "kimi-k2.5-coding-cn",
        wire: "kimi-k2.5",
        provider: "kimi-coding-cn",
        name: "Kimi K2.5 (CN Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "kimi-intl",
        wire: "kimi-k2.5",
        provider: "kimi-intl",
        name: "Kimi K2.5 (Intl API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "kimi-coding-intl",
        wire: "kimi-for-coding",
        provider: "kimi-coding-intl",
        name: "Kimi For Coding (Intl Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "kimi-k2.5-coding-intl",
        wire: "kimi-k2.5",
        provider: "kimi-coding-intl",
        name: "Kimi K2.5 (Intl Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-cn",
        wire: "qwen3-coder-plus",
        provider: "qwen-cn",
        name: "Qwen3 Coder Plus (CN API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-max-cn",
        wire: "qwen3-max",
        provider: "qwen-cn",
        name: "Qwen3 Max (CN API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-coding-cn",
        wire: "qwen3-coder-plus",
        provider: "qwen-coding-cn",
        name: "Qwen3 Coder Plus (CN Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen3.5-plus-coding-cn",
        wire: "qwen3.5-plus",
        provider: "qwen-coding-cn",
        name: "Qwen3.5 Plus (CN Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-intl",
        wire: "qwen3-coder-plus",
        provider: "qwen-intl",
        name: "Qwen3 Coder Plus (Intl API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-max-intl",
        wire: "qwen3-max",
        provider: "qwen-intl",
        name: "Qwen3 Max (Intl API)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen-coding-intl",
        wire: "qwen3-coder-plus",
        provider: "qwen-coding-intl",
        name: "Qwen3 Coder Plus (Intl Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "qwen3.5-plus-coding-intl",
        wire: "qwen3.5-plus",
        provider: "qwen-coding-intl",
        name: "Qwen3.5 Plus (Intl Coding Plan)",
        context_window: 256_000,
    },
    PresetModel {
        key: "step-5",
        wire: "step-5",
        provider: "stepfun",
        name: "Step-5 (StepFun)",
        context_window: 1_000_000,
    },
];

fn canonical_provider_id(id: &str) -> &str {
    ALIASES
        .iter()
        .find(|(alias, _)| *alias == id)
        .map(|(_, canonical)| *canonical)
        .unwrap_or(id)
}

fn find_provider(id: &str) -> Option<&'static BuiltinProvider> {
    let canonical = canonical_provider_id(id);
    PROVIDERS.iter().find(|provider| provider.id == canonical)
}

fn provider_config(spec: &BuiltinProvider) -> ModelProviderConfig {
    let mut extra_headers = IndexMap::new();
    if let Some(user_agent) = spec.user_agent {
        extra_headers.insert("User-Agent".to_owned(), user_agent.to_owned());
    }
    ModelProviderConfig {
        base_url: Some(spec.base_url.to_owned()),
        api_backend: Some(ApiBackend::ChatCompletions),
        env_key: Some(EnvKeys::new(spec.env_keys.iter().copied())),
        extra_headers,
        ..Default::default()
    }
}

/// Displayable credential status for the provider editor. No key material crosses this boundary.
pub struct ProviderStatus {
    pub id: String,
    pub base_url: String,
    pub source: Option<String>,
    pub env_keys: Vec<String>,
}

pub fn provider_statuses() -> Result<Vec<ProviderStatus>, &'static str> {
    let cfg = crate::config::load_agent_config_disk_only()
        .map_err(|_| "Could not read the Grok configuration")?;
    let ids = PROVIDERS.iter().map(|p| p.id).chain(
        cfg.model_providers
            .keys()
            .map(String::as_str)
            .filter(|id| !PROVIDERS.iter().any(|p| p.id == *id)),
    );
    Ok(ids
        .filter_map(|id| {
            let provider = resolve_provider_config(id, cfg.model_providers.get(id))?;
            let env_keys: Vec<String> = provider
                .env_key
                .as_ref()
                .map(|keys| keys.names().into_iter().map(str::to_owned).collect())
                .unwrap_or_default();
            let source = if provider
                .api_key
                .as_deref()
                .is_some_and(|key| !key.trim().is_empty())
            {
                Some("config.toml".into())
            } else if let Some(name) = env_keys.iter().find(|name| {
                xai_grok_login::auth_method::read_env_var(name).is_ok_and(|v| !v.trim().is_empty())
            }) {
                Some(name.clone())
            } else {
                provider
                    .auth_provider
                    .as_ref()
                    .and_then(|name| cfg.auth_providers.get(name))
                    .or(provider.auth.as_ref())
                    .filter(|auth| auth.is_usable())
                    .map(|_| "credential helper".into())
            };
            Some(ProviderStatus {
                id: id.to_owned(),
                base_url: provider.base_url.unwrap_or_default(),
                source,
                env_keys,
            })
        })
        .collect())
}

/// Env var names advertised by built-in providers, in definition order.
/// Tests unset them so a developer shell cannot make a preset look authenticated.
pub(crate) fn builtin_env_var_names() -> impl Iterator<Item = &'static str> {
    PROVIDERS
        .iter()
        .flat_map(|provider| provider.env_keys.iter().copied())
}

/// `true` for a built-in id, including the `glm` / `kimi` / `qwen` / `step` aliases.
pub(crate) fn is_builtin_provider(id: &str) -> bool {
    find_provider(id).is_some()
}

/// Built-in defaults, the user table, or the user table merged onto the defaults.
///
/// `None` only when `id` is not built-in and the user did not define it.
/// A non-empty user `api_key` replaces the built-in key. `env_key`, `api_backend`,
/// `auth`, and the scalar options replace the built-in value when set.
/// Header maps merge per key so a user `user-agent` overrides `User-Agent`
/// without dropping the rest of the built-in headers.
pub(crate) fn resolve_provider_config(
    id: &str,
    user_override: Option<&ModelProviderConfig>,
) -> Option<ModelProviderConfig> {
    match (find_provider(id).map(provider_config), user_override) {
        (Some(base), Some(user)) => Some(merge_provider(base, user)),
        (Some(base), None) => Some(base),
        (None, Some(user)) => Some(user.clone()),
        (None, None) => None,
    }
}

fn merge_provider(base: ModelProviderConfig, user: &ModelProviderConfig) -> ModelProviderConfig {
    let api_key = match user.api_key.as_deref().map(str::trim) {
        Some(key) if !key.is_empty() => user.api_key.clone(),
        _ => base.api_key.clone(),
    };
    ModelProviderConfig {
        base_url: user.base_url.clone().or(base.base_url),
        api_base_url: user.api_base_url.clone().or(base.api_base_url),
        env_key: user.env_key.clone().or(base.env_key),
        api_key,
        api_backend: user.api_backend.clone().or(base.api_backend),
        extra_headers: merge_named_map(base.extra_headers, &user.extra_headers, true),
        query_params: merge_named_map(base.query_params, &user.query_params, false),
        env_http_headers: merge_named_map(base.env_http_headers, &user.env_http_headers, true),
        auth_provider: user.auth_provider.clone().or(base.auth_provider),
        auth: user.auth.clone().or(base.auth),
        context_window: user.context_window.or(base.context_window),
        context_windows: user.context_windows.clone().or(base.context_windows),
        max_request_bytes: user.max_request_bytes.or(base.max_request_bytes),
    }
}

fn merge_named_map(
    mut base: IndexMap<String, String>,
    user: &IndexMap<String, String>,
    case_insensitive: bool,
) -> IndexMap<String, String> {
    for (key, value) in user {
        if case_insensitive
            && let Some(existing) = base
                .keys()
                .find(|candidate| candidate.eq_ignore_ascii_case(key))
                .cloned()
        {
            base.shift_remove(&existing);
        }
        base.insert(key.clone(), value.clone());
    }
    base
}

/// Exact host match. A suffix such as `api.deepseek.com.evil.example` is not a built-in host,
/// so an official Grok URL can never take this path.
pub(crate) fn is_builtin_third_party_base_url(base_url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(base_url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    THIRD_PARTY_HOSTS
        .iter()
        .any(|candidate| host.eq_ignore_ascii_case(candidate))
}

/// One preset, with `[model_providers.<id>]` already merged into its provider.
pub(crate) fn builtin_preset_model(
    key: &str,
    user_providers: &IndexMap<String, ModelProviderConfig>,
) -> Option<ModelEntry> {
    PRESETS
        .iter()
        .find(|preset| preset.key == key)
        .map(|preset| preset_entry(preset, user_providers))
}

/// Preset catalog entries in definition order.
/// Missing keys are appended, so callers that insert this after Grok defaults keep `grok-4.6` first.
pub(crate) fn builtin_preset_models(
    user_providers: &IndexMap<String, ModelProviderConfig>,
) -> IndexMap<String, ModelEntry> {
    PRESETS
        .iter()
        .map(|preset| (preset.key.to_owned(), preset_entry(preset, user_providers)))
        .collect()
}

fn preset_entry(
    spec: &PresetModel,
    user_providers: &IndexMap<String, ModelProviderConfig>,
) -> ModelEntry {
    let provider = resolve_provider_config(spec.provider, user_providers.get(spec.provider))
        .expect("preset provider id is a built-in provider");
    let mut info = ModelInfo::fallback(spec.wire);
    info.id = Some(spec.key.to_owned());
    info.model = spec.wire.to_owned();
    info.name = Some(spec.name.to_owned());
    info.base_url = provider.base_url.clone().unwrap_or_default();
    info.api_backend = provider
        .api_backend
        .clone()
        .unwrap_or(ApiBackend::ChatCompletions);
    info.extra_headers = provider.extra_headers.clone();
    info.query_params = provider.query_params.clone();
    info.env_http_headers = provider.env_http_headers.clone();
    info.supported_in_api = true;
    info.supports_backend_search = false;
    info.max_request_bytes = provider.max_request_bytes;
    apply_context_window(&mut info, spec.context_window, &provider);
    // Default built-ins have neither `auth_provider` nor inline `auth`, so this
    // stays `None`. `fail_closed` would make `has_own_credentials` true while the
    // env var is unset and would skip `grok login` for a fresh install.
    let auth_name = provider.auth_provider.clone().or_else(|| {
        provider
            .auth
            .as_ref()
            .map(|_| model_provider_auth_name(spec.provider))
    });
    ModelEntry {
        info,
        mtls_cert_dir: None,
        api_key: provider.api_key.clone(),
        env_key: provider.env_key.clone(),
        auth_provider: auth_name.map(xai_grok_login::AuthProviderRef::unresolved),
        api_base_url: provider.api_base_url.clone(),
    }
}

fn apply_context_window(info: &mut ModelInfo, preset_window: u64, provider: &ModelProviderConfig) {
    let preset = NonZeroU64::new(preset_window).expect("preset context window is non-zero");
    let user_set = provider.context_window.is_some()
        || provider
            .context_windows
            .as_ref()
            .is_some_and(|windows| !windows.is_empty());
    if !user_set {
        info.context_window = preset;
        return;
    }
    let scalar = provider.context_window.and_then(NonZeroU64::new);
    let listed = provider.context_windows.clone().unwrap_or_default();
    if let Some((window, choices)) = context_window_choices(scalar, &listed) {
        info.context_window = window;
        info.context_windows = choices;
    } else {
        info.context_window = preset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::auth_method::should_advertise_xai_api_key;
    use crate::agent::config::{
        CLI_CHAT_PROXY_BASE_URL_DEFAULT, Config, EndpointsConfig, default_model_entries,
        resolve_credentials, resolve_model_list,
    };
    use crate::agent::remote_config::{resolve_default_model, resolve_model_catalog};
    use xai_grok_test_support::EnvGuard;

    fn unset_credential_env() -> Vec<EnvGuard> {
        let mut names = Vec::new();
        for name in builtin_env_var_names() {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.extend(["XAI_API_KEY", "GROK_CODE_XAI_API_KEY", "GROK_DEFAULT_MODEL"]);
        names.into_iter().map(EnvGuard::unset).collect()
    }

    #[test]
    #[serial_test::serial]
    fn picker_requires_the_matching_provider_key() {
        let _env = unset_credential_env();
        let cfg = Config::default();
        let catalog = resolve_model_catalog(&cfg, None);
        let picker = |session, endpoints| {
            super::super::remote_config::available_models(&catalog, session, endpoints)
                .into_keys()
                .map(|id| id.0.to_string())
                .collect::<Vec<_>>()
        };
        assert!(picker(false, None).is_empty());
        let signed_in = picker(true, Some(&cfg.endpoints));
        assert!(!signed_in.is_empty());
        assert!(!signed_in.iter().any(|id| id == "step-5"));
        let _step = EnvGuard::set("STEPFUN_API_KEY", "test-step-key");
        assert_eq!(picker(false, None), ["step-5"]);
    }

    fn provider_base_url(id: &str) -> String {
        resolve_provider_config(id, None)
            .and_then(|provider| provider.base_url)
            .unwrap_or_else(|| panic!("built-in provider {id} should resolve"))
    }

    #[test]
    #[serial_test::serial]
    fn official_grok_defaults_stay_on_the_session_proxy() {
        let _env = unset_credential_env();
        let cfg = Config::new_from_toml_cfg(&toml::from_str("").expect("empty toml"))
            .expect("default config");
        assert!(
            cfg.model_providers.is_empty(),
            "built-ins must not be copied into model_providers"
        );

        let defaults = default_model_entries(&cfg.endpoints);
        let default_ids: Vec<&str> = defaults.keys().map(String::as_str).collect();
        assert_eq!(default_ids, ["grok-4.6", "grok-4.5"]);
        let grok = defaults.get("grok-4.6").expect("grok-4.6 default");
        assert_eq!(grok.info.base_url, CLI_CHAT_PROXY_BASE_URL_DEFAULT);
        assert!(grok.info.base_url.contains("cli-chat-proxy.grok.com"));

        let models = resolve_model_list(&cfg, None);
        assert_eq!(
            models.keys().next().map(String::as_str),
            Some("grok-4.6"),
            "presets append after the bundled Grok models"
        );
        assert!(
            !should_advertise_xai_api_key(false, models.values()),
            "unset provider env vars must not advertise xai.api_key"
        );
        let grok = models.get("grok-4.6").expect("grok-4.6");
        assert!(!grok.has_own_credentials());
        let session = resolve_credentials(grok, Some("session-jwt"));
        assert_eq!(session.api_key.as_deref(), Some("session-jwt"));
        assert_eq!(session.base_url, CLI_CHAT_PROXY_BASE_URL_DEFAULT);

        let catalog = resolve_model_catalog(&cfg, None);
        let (default_id, _, _) = resolve_default_model(&cfg, &catalog, true);
        assert_eq!(default_id, "grok-4.6");
    }

    #[test]
    fn builtin_provider_base_urls_include_aliases_and_reject_lookalikes() {
        let expected = [
            ("deepseek", "https://api.deepseek.com/v1"),
            ("glm-cn", "https://open.bigmodel.cn/api/paas/v4"),
            ("glm", "https://open.bigmodel.cn/api/paas/v4"),
            (
                "glm-coding-cn",
                "https://open.bigmodel.cn/api/coding/paas/v4",
            ),
            ("glm-intl", "https://api.z.ai/api/paas/v4"),
            ("glm-coding-intl", "https://api.z.ai/api/coding/paas/v4"),
            ("kimi-cn", "https://api.moonshot.cn/v1"),
            ("kimi", "https://api.moonshot.cn/v1"),
            ("kimi-coding-cn", "https://api.kimi.com/coding/v1"),
            ("kimi-intl", "https://api.moonshot.ai/v1"),
            ("kimi-coding-intl", "https://api.kimi.ai/coding/v1"),
            (
                "qwen-cn",
                "https://dashscope.aliyuncs.com/compatible-mode/v1",
            ),
            ("qwen", "https://dashscope.aliyuncs.com/compatible-mode/v1"),
            ("qwen-coding-cn", "https://coding.dashscope.aliyuncs.com/v1"),
            (
                "qwen-intl",
                "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
            ),
            (
                "qwen-coding-intl",
                "https://coding-intl.dashscope.aliyuncs.com/v1",
            ),
            ("stepfun", "https://co.air-outer.com/v1"),
            ("step", "https://co.air-outer.com/v1"),
        ];
        for (id, url) in expected {
            assert!(is_builtin_provider(id), "{id}");
            assert_eq!(provider_base_url(id), url, "{id}");
            assert_eq!(
                resolve_provider_config(id, None).and_then(|provider| provider.api_backend),
                Some(ApiBackend::ChatCompletions),
                "{id}"
            );
        }
        assert!(!is_builtin_provider("grok"));
        assert!(resolve_provider_config("not-a-provider", None).is_none());
        assert!(is_builtin_third_party_base_url(
            "https://api.deepseek.com/v1"
        ));
        assert!(!is_builtin_third_party_base_url(
            CLI_CHAT_PROXY_BASE_URL_DEFAULT
        ));
        assert!(!is_builtin_third_party_base_url(
            "https://api.deepseek.com.evil.example/v1"
        ));
        assert!(!is_builtin_third_party_base_url(
            "https://not-api.deepseek.com/v1"
        ));
        assert!(is_builtin_third_party_base_url(
            "https://co.air-outer.com/v1"
        ));
        assert!(!is_builtin_third_party_base_url(
            "https://co.air-outer.com.evil.example/v1"
        ));
        assert!(!is_builtin_third_party_base_url(
            "https://not-co.air-outer.com/v1"
        ));
        assert!(!is_builtin_third_party_base_url("not a url"));
    }

    #[test]
    fn kimi_coding_plan_sets_coding_agent_user_agent() {
        for id in ["kimi-coding-cn", "kimi-coding-intl"] {
            let provider = resolve_provider_config(id, None).expect(id);
            assert_eq!(
                provider.extra_headers.get("User-Agent").map(String::as_str),
                Some("KimiCLI/1.0"),
                "{id}"
            );
        }
        for id in [
            "kimi-cn",
            "kimi-intl",
            "deepseek",
            "glm-cn",
            "qwen-cn",
            "stepfun",
        ] {
            let provider = resolve_provider_config(id, None).expect(id);
            assert!(
                provider.extra_headers.is_empty(),
                "{id} should not force a User-Agent"
            );
        }
    }

    #[test]
    #[serial_test::serial]
    fn preset_entries_use_provider_urls_without_fail_closed_auth() {
        let _env = unset_credential_env();
        let expected = [
            (
                "deepseek-chat",
                "deepseek-chat",
                "deepseek",
                "DeepSeek Chat",
                128_000_u64,
            ),
            (
                "deepseek-reasoner",
                "deepseek-reasoner",
                "deepseek",
                "DeepSeek Reasoner",
                128_000,
            ),
            ("glm-cn", "glm-5", "glm-cn", "GLM-5 (CN API)", 200_000),
            (
                "glm-coding-cn",
                "glm-5",
                "glm-coding-cn",
                "GLM-5 (CN Coding Plan)",
                200_000,
            ),
            (
                "glm-4.7-coding-cn",
                "glm-4.7",
                "glm-coding-cn",
                "GLM-4.7 (CN Coding Plan)",
                200_000,
            ),
            ("glm-intl", "glm-5", "glm-intl", "GLM-5 (Intl API)", 200_000),
            (
                "glm-coding-intl",
                "glm-5",
                "glm-coding-intl",
                "GLM-5 (Intl Coding Plan)",
                200_000,
            ),
            (
                "glm-4.7-coding-intl",
                "glm-4.7",
                "glm-coding-intl",
                "GLM-4.7 (Intl Coding Plan)",
                200_000,
            ),
            (
                "kimi-cn",
                "kimi-k2.5",
                "kimi-cn",
                "Kimi K2.5 (CN API)",
                256_000,
            ),
            (
                "kimi-coding-cn",
                "kimi-for-coding",
                "kimi-coding-cn",
                "Kimi For Coding (CN Coding Plan)",
                256_000,
            ),
            (
                "kimi-k2.5-coding-cn",
                "kimi-k2.5",
                "kimi-coding-cn",
                "Kimi K2.5 (CN Coding Plan)",
                256_000,
            ),
            (
                "kimi-intl",
                "kimi-k2.5",
                "kimi-intl",
                "Kimi K2.5 (Intl API)",
                256_000,
            ),
            (
                "kimi-coding-intl",
                "kimi-for-coding",
                "kimi-coding-intl",
                "Kimi For Coding (Intl Coding Plan)",
                256_000,
            ),
            (
                "kimi-k2.5-coding-intl",
                "kimi-k2.5",
                "kimi-coding-intl",
                "Kimi K2.5 (Intl Coding Plan)",
                256_000,
            ),
            (
                "qwen-cn",
                "qwen3-coder-plus",
                "qwen-cn",
                "Qwen3 Coder Plus (CN API)",
                256_000,
            ),
            (
                "qwen-max-cn",
                "qwen3-max",
                "qwen-cn",
                "Qwen3 Max (CN API)",
                256_000,
            ),
            (
                "qwen-coding-cn",
                "qwen3-coder-plus",
                "qwen-coding-cn",
                "Qwen3 Coder Plus (CN Coding Plan)",
                256_000,
            ),
            (
                "qwen3.5-plus-coding-cn",
                "qwen3.5-plus",
                "qwen-coding-cn",
                "Qwen3.5 Plus (CN Coding Plan)",
                256_000,
            ),
            (
                "qwen-intl",
                "qwen3-coder-plus",
                "qwen-intl",
                "Qwen3 Coder Plus (Intl API)",
                256_000,
            ),
            (
                "qwen-max-intl",
                "qwen3-max",
                "qwen-intl",
                "Qwen3 Max (Intl API)",
                256_000,
            ),
            (
                "qwen-coding-intl",
                "qwen3-coder-plus",
                "qwen-coding-intl",
                "Qwen3 Coder Plus (Intl Coding Plan)",
                256_000,
            ),
            (
                "qwen3.5-plus-coding-intl",
                "qwen3.5-plus",
                "qwen-coding-intl",
                "Qwen3.5 Plus (Intl Coding Plan)",
                256_000,
            ),
            ("step-5", "step-5", "stepfun", "Step-5 (StepFun)", 1_000_000),
        ];
        let presets = builtin_preset_models(&IndexMap::new());
        assert_eq!(presets.len(), expected.len());
        for (key, wire, provider, name, window) in expected {
            let entry = presets.get(key).unwrap_or_else(|| panic!("missing {key}"));
            assert_eq!(entry.info.id.as_deref(), Some(key));
            assert_eq!(entry.info.model, wire);
            assert_eq!(entry.info.name.as_deref(), Some(name));
            assert_eq!(entry.info.context_window.get(), window);
            assert_eq!(entry.info.base_url, provider_base_url(provider));
            assert_eq!(entry.info.api_backend, ApiBackend::ChatCompletions);
            assert!(entry.info.supported_in_api);
            assert!(!entry.info.supports_backend_search);
            assert!(entry.api_base_url.is_none());
            assert!(entry.auth_provider.is_none());
            assert!(entry.api_key.is_none());
            assert!(!entry.has_own_credentials(), "{key}");
        }
        let coding = presets.get("kimi-coding-cn").expect("kimi coding preset");
        assert_eq!(
            coding
                .info
                .extra_headers
                .get("User-Agent")
                .map(String::as_str),
            Some("KimiCLI/1.0")
        );
    }

    #[test]
    fn user_api_key_merges_onto_glm_coding_preset() {
        let raw: toml::Value = toml::from_str(
            r#"
            [model_providers.glm-coding-cn]
            api_key = "sk-custom"

            [model.glm-coding-cn]
            api_key = "sk-model"

            [model.via-alias]
            model_provider = "glm"
            "#,
        )
        .expect("toml");
        let cfg = Config::new_from_toml_cfg(&raw).expect("config");
        assert!(
            cfg.config_warnings
                .iter()
                .all(|warning| !warning.reason.contains("not defined")),
            "built-in provider ids are defined: {:?}",
            cfg.config_warnings
        );
        let resolved = resolve_model_list(&cfg, None);
        let preset = resolved.get("glm-coding-cn").expect("preset");
        // The model table's api_key wins over the provider table, and the built-in URL stays.
        assert_eq!(preset.api_key.as_deref(), Some("sk-model"));
        assert_eq!(
            preset.info.base_url,
            "https://open.bigmodel.cn/api/coding/paas/v4"
        );
        assert_eq!(preset.info.model, "glm-5");
        assert_eq!(preset.info.api_backend, ApiBackend::ChatCompletions);

        let sibling = resolved
            .get("glm-4.7-coding-cn")
            .expect("sibling preset inherits the provider key");
        assert_eq!(sibling.api_key.as_deref(), Some("sk-custom"));
        assert_eq!(sibling.info.base_url, preset.info.base_url);
        assert_eq!(sibling.info.model, "glm-4.7");

        let alias = resolved.get("via-alias").expect("alias provider");
        assert_eq!(alias.info.base_url, "https://open.bigmodel.cn/api/paas/v4");
        assert!(alias.auth_provider.is_none());

        let mut prefetched = IndexMap::new();
        prefetched.insert(
            "grok-4.6".to_owned(),
            ModelEntry::fallback("grok-4.6", &EndpointsConfig::default()),
        );
        let with_prefetch = resolve_model_list(&cfg, Some(prefetched));
        assert_eq!(
            with_prefetch.keys().next().map(String::as_str),
            Some("grok-4.6")
        );
        let inherited = with_prefetch.get("glm-coding-cn").expect("preset base");
        assert_eq!(inherited.api_key.as_deref(), Some("sk-model"));
        assert_eq!(
            inherited.info.base_url,
            "https://open.bigmodel.cn/api/coding/paas/v4"
        );
        assert_eq!(inherited.info.model, "glm-5");
    }

    #[test]
    fn standard_catalog_appends_presets_after_prefetched_grok_models() {
        let cfg = Config::default();
        let mut prefetched = IndexMap::new();
        prefetched.insert(
            "grok-4.6".to_owned(),
            ModelEntry::fallback("grok-4.6", &EndpointsConfig::default()),
        );
        prefetched.insert(
            "grok-4.5".to_owned(),
            ModelEntry::fallback("grok-4.5", &EndpointsConfig::default()),
        );
        let catalog = resolve_model_catalog(&cfg, Some(prefetched));
        assert_eq!(catalog.keys().next().map(String::as_str), Some("grok-4.6"));
        let grok_at = catalog
            .keys()
            .position(|key| key == "grok-4.6")
            .expect("prefetched grok-4.6");
        let deepseek_at = catalog
            .keys()
            .position(|key| key == "deepseek-chat")
            .expect("deepseek preset");
        assert!(grok_at < deepseek_at);
        for key in [
            "deepseek-chat",
            "deepseek-reasoner",
            "glm-cn",
            "glm-coding-cn",
            "glm-intl",
            "glm-coding-intl",
            "kimi-cn",
            "kimi-coding-cn",
            "kimi-intl",
            "kimi-coding-intl",
            "qwen-cn",
            "qwen-coding-cn",
            "qwen-intl",
            "qwen-coding-intl",
            "step-5",
        ] {
            assert!(catalog.contains_key(key), "missing {key}");
        }
        assert_eq!(
            catalog
                .get("glm-coding-cn")
                .map(|entry| entry.info.base_url.as_str()),
            Some("https://open.bigmodel.cn/api/coding/paas/v4")
        );

        let mut custom = Config::default();
        custom.endpoints.models_base_url = Some("https://enterprise.example/v1".to_owned());
        assert!(custom.endpoints.has_custom_endpoint());
        let mut listed = IndexMap::new();
        listed.insert(
            "acme-model".to_owned(),
            ModelEntry::fallback("acme-model", &custom.endpoints),
        );
        let isolated = resolve_model_catalog(&custom, Some(listed));
        assert!(isolated.contains_key("acme-model"));
        assert!(!isolated.contains_key("deepseek-chat"));
        assert!(!isolated.contains_key("glm-coding-cn"));
        assert!(!isolated.contains_key("kimi-coding-cn"));
        assert!(!isolated.contains_key("qwen-coding-cn"));
        assert!(!isolated.contains_key("step-5"));
        assert!(!isolated.contains_key("grok-4.6"));
    }

    #[test]
    #[serial_test::serial]
    fn xai_api_key_does_not_leak_to_builtin_third_party_presets() {
        let _env = unset_credential_env();
        let _xai = EnvGuard::set("XAI_API_KEY", "xai-secret");
        let cfg = Config::default();
        let models = resolve_model_list(&cfg, None);
        for id in [
            "deepseek-chat",
            "glm-coding-cn",
            "kimi-coding-cn",
            "qwen-coding-cn",
            "step-5",
        ] {
            let model = models.get(id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(!model.has_own_credentials(), "{id}");
            assert_eq!(resolve_credentials(model, None).api_key, None, "{id}");
            assert_eq!(
                resolve_credentials(model, Some("session-jwt")).api_key,
                None,
                "{id} must not receive the Grok session"
            );
        }
        let grok = models.get("grok-4.6").expect("grok-4.6");
        assert_eq!(
            resolve_credentials(grok, Some("session-jwt"))
                .api_key
                .as_deref(),
            Some("session-jwt")
        );
        assert_eq!(
            resolve_credentials(grok, None).api_key.as_deref(),
            Some("xai-secret")
        );
    }

    #[test]
    #[serial_test::serial]
    fn stepfun_preset_supports_env_key_precedence_overrides_and_step_alias() {
        let _env = unset_credential_env();
        let _step = EnvGuard::set("STEP_API_KEY", "step-fallback");
        let models = resolve_model_list(&Config::default(), None);
        let step = models.get("step-5").expect("step-5 preset");
        let fallback = resolve_credentials(step, None);
        assert_eq!(fallback.api_key.as_deref(), Some("step-fallback"));
        assert_eq!(fallback.base_url, "https://co.air-outer.com/v1");

        let _primary = EnvGuard::set("STEPFUN_API_KEY", "stepfun-primary");
        let primary = resolve_credentials(step, None);
        assert_eq!(primary.api_key.as_deref(), Some("stepfun-primary"));
        assert_eq!(primary.base_url, "https://co.air-outer.com/v1");

        let raw: toml::Value = toml::from_str(
            r#"
            [model_providers.stepfun]
            api_key = "sk-step-override"

            [model.my-step]
            model_provider = "step"
            "#,
        )
        .expect("toml");
        let cfg = Config::new_from_toml_cfg(&raw).expect("config");
        assert!(
            cfg.config_warnings
                .iter()
                .all(|warning| !warning.reason.contains("not defined")),
            "built-in provider ids are defined: {:?}",
            cfg.config_warnings
        );
        let resolved = resolve_model_list(&cfg, None);
        let preset = resolved.get("step-5").expect("step-5");
        assert_eq!(preset.info.base_url, "https://co.air-outer.com/v1");
        assert_eq!(preset.info.api_backend, ApiBackend::ChatCompletions);
        let overridden = resolve_credentials(preset, None);
        assert_eq!(overridden.api_key.as_deref(), Some("sk-step-override"));
        assert_eq!(overridden.base_url, "https://co.air-outer.com/v1");

        let custom = resolved.get("my-step").expect("step alias");
        assert_eq!(custom.info.base_url, "https://co.air-outer.com/v1");
        assert_eq!(custom.info.api_backend, ApiBackend::ChatCompletions);
    }
}
