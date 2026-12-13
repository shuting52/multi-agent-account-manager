use serde::{Deserialize, Serialize};
use std::sync::{OnceLock, RwLock};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProviderId(String);

impl ProviderId {
  pub fn muse() -> Self {
    Self("muse".to_string())
  }

  pub fn hark() -> Self {
    Self("hark".to_string())
  }

  pub fn cue() -> Self {
    Self("cue".to_string())
  }

  pub fn xiaodou() -> Self {
    Self("xiaodou".to_string())
  }

  pub fn dot() -> Self {
    Self("dot".to_string())
  }

  pub fn chatgpt() -> Self {
    Self("chatgpt".to_string())
  }

  pub fn doubao() -> Self {
    Self("doubao".to_string())
  }

  pub fn jimeng() -> Self {
    Self("jimeng".to_string())
  }

  pub fn claude() -> Self {
    Self("claude".to_string())
  }

  pub fn dola() -> Self {
    Self("dola".to_string())
  }

  pub fn workbuddy() -> Self {
    Self("workbuddy".to_string())
  }

  pub fn wabi() -> Self {
    Self("wabi".to_string())
  }

  pub fn deepseek() -> Self {
    Self("deepseek".to_string())
  }

  pub fn api() -> Self {
    Self("api".to_string())
  }

  pub fn cli() -> Self {
    Self("cli".to_string())
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }

  pub fn is_muse(&self) -> bool {
    self.0 == "muse"
  }

  pub fn is_hark(&self) -> bool {
    self.0 == "hark"
  }

  pub fn is_cue(&self) -> bool {
    self.0 == "cue"
  }

  pub fn is_xiaodou(&self) -> bool {
    self.0 == "xiaodou"
  }

  pub fn is_dot(&self) -> bool {
    self.0 == "dot"
  }

  pub fn is_chatgpt(&self) -> bool {
    self.0 == "chatgpt"
  }

  pub fn is_doubao(&self) -> bool {
    self.0 == "doubao"
  }

  pub fn is_jimeng(&self) -> bool {
    self.0 == "jimeng"
  }

  pub fn is_claude(&self) -> bool {
    self.0 == "claude"
  }

  pub fn is_dola(&self) -> bool {
    self.0 == "dola"
  }

  pub fn is_workbuddy(&self) -> bool {
    self.0 == "workbuddy"
  }

  pub fn is_wabi(&self) -> bool {
    self.0 == "wabi"
  }

  pub fn is_deepseek(&self) -> bool {
    self.0 == "deepseek"
  }

  pub fn is_api(&self) -> bool {
    self.0 == "api"
  }

  pub fn is_cli(&self) -> bool {
    self.0 == "cli"
  }

  #[cfg_attr(not(desktop), allow(dead_code))]
  pub fn is_external(&self) -> bool {
    self.is_api() || self.is_cli()
  }

  pub fn is_builtin(&self) -> bool {
    matches!(
      self.as_str(),
      "muse"
        | "hark"
        | "cue"
        | "xiaodou"
        | "dot"
        | "instinct"
        | "grok"
        | "chatgpt"
        | "doubao"
        | "jimeng"
        | "claude"
        | "dola"
        | "workbuddy"
        | "wabi"
        | "deepseek"
    )
  }

  pub fn is_custom(&self) -> bool {
    self.0.starts_with("custom-") && self.0.len() > "custom-".len()
  }

  pub fn parse(value: &str) -> Option<Self> {
    let clean = value.trim().to_ascii_lowercase();
    let id = Self(clean);
    if id.is_builtin() || id.is_external() {
      Some(id)
    } else if let Some(suffix) = id.as_str().strip_prefix("custom-") {
      if (2..=40).contains(&suffix.len())
        && suffix
          .bytes()
          .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
      {
        Some(id)
      } else {
        None
      }
    } else {
      None
    }
  }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
  pub id: ProviderId,
  pub name: String,
  pub short_name: String,
  pub enabled: bool,
  pub status_text: String,
  pub entry_url: String,
  /// 直接登录页：新增/重新登录打开账号页时优先用它，没有就回落 entry_url。
  /// 只填有把握的登录地址，不确定的留 None，绝不编地址。
  #[serde(default)]
  pub login_url: Option<String>,
  pub homepage_url: String,
  pub callback_origins: Vec<String>,
  pub verified_methods: Vec<String>,
  /// 登录方式：web（内嵌网页登录）或 app（没有网页版，只能打开手机 App）。
  #[serde(default)]
  pub login_kind: Option<String>,
  /// app 登录时要拉起的安卓包名（仅 login_kind == "app" 时有值）。
  #[serde(default)]
  pub app_package: Option<String>,
  /// app 登录时没装 App 就去的应用商店链接（仅 login_kind == "app" 时有值）。
  #[serde(default)]
  pub store_url: Option<String>,
  #[serde(default)]
  pub is_custom: bool,
}

#[derive(Debug, Clone)]
pub struct ProviderSpec {
  pub info: ProviderInfo,
  pub allowed_hosts: Vec<String>,
}

impl ProviderSpec {
  pub fn cookie_hosts(&self) -> Vec<String> {
    let mut hosts = self.allowed_hosts.clone();
    if Url::parse(&self.info.entry_url).is_ok_and(|url| url.host_str() == Some("gemini.google.com"))
      && !hosts.iter().any(|host| host == "google.com")
    {
      hosts.push("google.com".to_string());
    }
    hosts
  }
}

fn builtin_web_provider(id: &str, name: &str, entry: &str, allowed_hosts: &[&str]) -> ProviderSpec {
  let entry_url = Url::parse(entry).expect("valid built-in provider entry");
  ProviderSpec {
    info: ProviderInfo {
      id: ProviderId(id.to_string()),
      name: name.to_string(),
      short_name: name.to_string(),
      enabled: true,
      status_text: "网页隔离".to_string(),
      entry_url: entry.to_string(),
      homepage_url: entry.to_string(),
      callback_origins: vec![entry_url.origin().ascii_serialization()],
      verified_methods: vec!["cookie".to_string()],
      login_url: None,
      login_kind: Some("web".to_string()),
      app_package: None,
      store_url: None,
      is_custom: false,
    },
    allowed_hosts: allowed_hosts.iter().map(ToString::to_string).collect(),
  }
}

pub fn builtin_provider_specs() -> Vec<ProviderSpec> {
  vec![
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::muse(),
        name: "Muse · Meta".to_string(),
        short_name: "Muse".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        entry_url: "https://muse.ai/".to_string(),
        homepage_url: "https://muse.ai/".to_string(),
        callback_origins: vec![
          "https://muse.ai".to_string(),
          "https://www.muse.ai".to_string(),
        ],
        verified_methods: vec!["email".to_string(), "phone".to_string()],
        login_url: None,
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        is_custom: false,
      },
      allowed_hosts: vec![
        "muse.ai".to_string(),
        "metaaivm.com".to_string(),
        "meta.com".to_string(),
        "meta.ai".to_string(),
        "metaaiusercontent.com".to_string(),
        "ecto1usercontent.com".to_string(),
        "meta-agents-apps.workers.dev".to_string(),
        "facebook.com".to_string(),
        "fbsbx.com".to_string(),
        "fbcdn.net".to_string(),
        "instagram.com".to_string(),
        "cdninstagram.com".to_string(),
        "fb.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    builtin_web_provider("instinct", "Instinct", "https://app.instinct.com/", &["instinct.com"]),
    builtin_web_provider(
      "grok",
      "Grok Bot",
      "https://x.com/i/chat",
      &[
        "x.com", "twitter.com", "grok.com", "x.ai", "cursor.com", "accounts.google.com",
        "appleid.apple.com", "idmsa.apple.com", "github.com",
      ],
    ),
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::hark(),
        name: "Hark".to_string(),
        short_name: "Hark".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        entry_url: "https://app.hark.com/".to_string(),
        homepage_url: "https://hark.com/".to_string(),
        callback_origins: vec![
          "https://app.hark.com".to_string(),
          "https://hark.com".to_string(),
        ],
        verified_methods: vec![
          "email".to_string(),
          "phone".to_string(),
          "apple".to_string(),
        ],
        login_url: None,
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        is_custom: false,
      },
      allowed_hosts: vec![
        "app.hark.com".to_string(),
        "hark.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::cue(),
        name: "Cue · Manus".to_string(),
        short_name: "Cue".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        entry_url: "https://cue.im/login?from=desktop&type=signIn&desktopAgents=1&redirectUrl=https%3A%2F%2Fcue.im%2Flogin-success%3FdesktopAgents%3D1%26agentsScheme%3Dcuedev".to_string(),
        homepage_url: "https://cue.im/".to_string(),
        callback_origins: vec![
          "https://cue.im".to_string(),
          "https://www.cue.im".to_string(),
          "https://manus.im".to_string(),
          "https://www.manus.im".to_string(),
        ],
        verified_methods: vec![
          "email".to_string(),
          "google".to_string(),
          "apple".to_string(),
        ],
        login_url: None,
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        is_custom: false,
      },
      allowed_hosts: vec![
        "cue.im".to_string(),
        "manus.im".to_string(),
        "api.manus.im".to_string(),
        "manuscdn.com".to_string(),
        "manus.space".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
        // 微软登录（登录页上的 Microsoft 按钮）：授权页与个人账号登录页，
        // 不在表里时点按钮后导航直接被拦，等于按钮失灵。
        "login.microsoftonline.com".to_string(),
        "login.live.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::xiaodou(),
        name: "小豆 · 豆包".to_string(),
        short_name: "小豆".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        entry_url: "https://www.doubao.com/".to_string(),
        homepage_url: "https://www.doubao.com/".to_string(),
        callback_origins: vec![
          "https://www.doubao.com".to_string(),
          "https://doubao.com".to_string(),
        ],
        verified_methods: vec![
          "phone".to_string(),
          "douyin".to_string(),
          "cookie".to_string(),
        ],
        login_url: None,
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        is_custom: false,
      },
      allowed_hosts: vec![
        "doubao.com".to_string(),
        "bytedance.com".to_string(),
        "snssdk.com".to_string(),
        "feishu.cn".to_string(),
        "douyin.com".to_string(),
        "byteimg.com".to_string(),
        "bytednsdoc.com".to_string(),
        "bytegecko.com".to_string(),
        "cmpassport.com".to_string(),
        "zjbyte.com".to_string(),
        "zijieapi.com".to_string(),
        "toutiao.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::dot(),
        name: "ChatGPT · Dot".to_string(),
        short_name: "Dot".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        entry_url: "https://chatgpt.com/dots".to_string(),
        homepage_url: "https://chatgpt.com/dots".to_string(),
        callback_origins: vec![
          "https://chatgpt.com".to_string(),
          "https://chat.openai.com".to_string(),
        ],
        verified_methods: vec![
          "email".to_string(),
          "google".to_string(),
          "apple".to_string(),
          "cookie".to_string(),
        ],
        login_url: None,
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        is_custom: false,
      },
      allowed_hosts: vec![
        "chatgpt.com".to_string(),
        "chat.openai.com".to_string(),
        "openai.com".to_string(),
        "auth.openai.com".to_string(),
        "auth0.openai.com".to_string(),
        "codex-cloud-backend.chatgpt.com".to_string(),
        "oaistatic.com".to_string(),
        "oaiusercontent.com".to_string(),
        "cdn.oaistatic.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::chatgpt(),
        name: "ChatGPT".to_string(),
        short_name: "ChatGPT".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://chatgpt.com/".to_string(),
        login_url: Some("https://chatgpt.com/auth/login".to_string()),
        homepage_url: "https://chatgpt.com/".to_string(),
        callback_origins: vec!["https://chatgpt.com".to_string()],
        verified_methods: vec![
          "email".to_string(),
          "google".to_string(),
          "apple".to_string(),
        ],
        is_custom: false,
      },
      allowed_hosts: vec![
        "chatgpt.com".to_string(),
        "openai.com".to_string(),
        "auth.openai.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::doubao(),
        name: "豆包".to_string(),
        short_name: "豆包".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://www.doubao.com/".to_string(),
        login_url: None,
        homepage_url: "https://www.doubao.com/".to_string(),
        callback_origins: vec!["https://www.doubao.com".to_string()],
        verified_methods: vec!["phone".to_string(), "email".to_string()],
        is_custom: false,
      },
      allowed_hosts: vec![
        "doubao.com".to_string(),
        "bytedance.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::jimeng(),
        name: "即梦".to_string(),
        short_name: "即梦".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://jimeng.jianying.com/".to_string(),
        login_url: None,
        homepage_url: "https://jimeng.jianying.com/".to_string(),
        callback_origins: vec!["https://jimeng.jianying.com".to_string()],
        verified_methods: vec!["phone".to_string()],
        is_custom: false,
      },
      allowed_hosts: vec![
        "jimeng.jianying.com".to_string(),
        "jianying.com".to_string(),
        "bytedance.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::claude(),
        name: "Claude".to_string(),
        short_name: "Claude".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://claude.ai/".to_string(),
        login_url: Some("https://claude.ai/login".to_string()),
        homepage_url: "https://claude.ai/".to_string(),
        callback_origins: vec!["https://claude.ai".to_string()],
        verified_methods: vec![
          "email".to_string(),
          "google".to_string(),
          "apple".to_string(),
        ],
        is_custom: false,
      },
      allowed_hosts: vec![
        "claude.ai".to_string(),
        "anthropic.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::dola(),
        name: "Dola".to_string(),
        short_name: "Dola".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://www.dola.com/".to_string(),
        login_url: None,
        homepage_url: "https://dola.ai/".to_string(),
        callback_origins: vec!["https://dola.ai".to_string()],
        verified_methods: vec!["google".to_string(), "email".to_string()],
        is_custom: false,
      },
      allowed_hosts: vec![
        "dola.ai".to_string(),
        "dola.com".to_string(),
        "ciciai.com".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::workbuddy(),
        name: "WorkBuddy".to_string(),
        short_name: "WorkBuddy".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://www.workbuddy.cn/app".to_string(), // 网页版在 /app，首页只是下载页
        login_url: None,
        homepage_url: "https://www.workbuddy.cn/".to_string(),
        callback_origins: vec!["https://www.workbuddy.cn".to_string()],
        verified_methods: vec!["phone".to_string(), "email".to_string()],
        is_custom: false,
      },
      allowed_hosts: vec![
        "workbuddy.cn".to_string(),
        "workbuddy.ai".to_string(),
        "wx.qq.com".to_string(),
        "ssl.ptlogin2.qq.com".to_string(),
        // 0.2.28：微信扫码登录（登录页上的微信按钮，走 open.weixin.qq.com 的
        // 二维码页）与 QQ 登录授权页，之前不在表里，点按钮后导航直接被拦。
        "open.weixin.qq.com".to_string(),
        "graph.qq.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::wabi(),
        name: "Wabi".to_string(),
        short_name: "Wabi".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        // Wabi 没有网页版（iPhone / Android / Mac 客户端 only），点新增直接拉起手机 App。
        login_kind: Some("app".to_string()),
        app_package: Some("ai.wabi.android.app".to_string()),
        store_url: Some("https://play.google.com/store/apps/details?id=ai.wabi.android.app".to_string()),
        entry_url: "https://wabi.ai/".to_string(),
        login_url: None,
        homepage_url: "https://wabi.ai/".to_string(),
        callback_origins: vec!["https://wabi.ai".to_string()],
        verified_methods: vec![
          "email".to_string(),
          "google".to_string(),
          "apple".to_string(),
        ],
        is_custom: false,
      },
      allowed_hosts: vec![
        "wabi.ai".to_string(),
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
    ProviderSpec {
      info: ProviderInfo {
        id: ProviderId::deepseek(),
        name: "DeepSeek".to_string(),
        short_name: "DeepSeek".to_string(),
        enabled: true,
        status_text: "已启用".to_string(),
        login_kind: Some("web".to_string()),
        app_package: None,
        store_url: None,
        entry_url: "https://chat.deepseek.com/".to_string(),
        login_url: None,
        homepage_url: "https://chat.deepseek.com/".to_string(),
        callback_origins: vec!["https://chat.deepseek.com".to_string()],
        verified_methods: vec!["phone".to_string(), "email".to_string()],
        is_custom: false,
      },
      allowed_hosts: vec![
        "chat.deepseek.com".to_string(),
        "deepseek.com".to_string(),
        "api.deepseek.com".to_string(),
        // 0.2.28：Apple 登录（登录页上的 Apple 按钮）：授权页与账号管理页，
        // 之前不在表里，点按钮后导航直接被拦，等于按钮失灵。
        "appleid.apple.com".to_string(),
        "idmsa.apple.com".to_string(),
      ],
    },
  ]
}

static CUSTOM_PROVIDERS_REGISTRY: OnceLock<RwLock<Vec<ProviderSpec>>> = OnceLock::new();

fn custom_registry() -> &'static RwLock<Vec<ProviderSpec>> {
  CUSTOM_PROVIDERS_REGISTRY.get_or_init(|| RwLock::new(Vec::new()))
}

pub fn sync_custom_providers(records: &[crate::storage::CustomProviderRecord]) {
  let specs = records
    .iter()
    .filter_map(|rec| {
      let id = ProviderId::parse(&rec.id).filter(|p| p.is_custom())?;
      let parsed = Url::parse(rec.entry_url.trim()).ok()?;
      if parsed.scheme() != "https" {
        return None;
      }
      let host = parsed.host_str()?.trim().to_ascii_lowercase();
      if host.is_empty() {
        return None;
      }
      let origin = parsed.origin().ascii_serialization();
      let mut allowed = vec![host];
      for extra in &rec.allowed_hosts {
        let clean = extra.trim().trim_start_matches('.').to_ascii_lowercase();
        if !clean.is_empty() && !allowed.contains(&clean) {
          allowed.push(clean);
        }
      }
      if !allowed.iter().any(|h| h == "*") {
        allowed.push("*".to_string());
      }
      let short_name = if rec.short_name.trim().is_empty() {
        rec.name.trim().to_string()
      } else {
        rec.short_name.trim().to_string()
      };
      Some(ProviderSpec {
        info: ProviderInfo {
          id,
          name: rec.name.trim().to_string(),
          short_name,
          enabled: true,
          status_text: "自定义站点".to_string(),
          entry_url: parsed.to_string(),
          homepage_url: origin.clone(),
          callback_origins: vec![origin],
          verified_methods: vec!["email".to_string(), "cookie".to_string()],
          login_url: None,
          login_kind: Some("web".to_string()),
          app_package: None,
          store_url: None,
          is_custom: true,
        },
        allowed_hosts: allowed,
      })
    })
    .collect::<Vec<_>>();
  if let Ok(mut guard) = custom_registry().write() {
    *guard = specs;
  }
}

pub fn resolve_provider(id: &ProviderId) -> Option<ProviderSpec> {
  if id.is_builtin() {
    return builtin_provider_specs()
      .into_iter()
      .find(|p| &p.info.id == id);
  }
  if id.is_custom() {
    if let Ok(guard) = custom_registry().read() {
      return guard.iter().find(|p| &p.info.id == id).cloned();
    }
  }
  None
}

pub fn all_provider_infos() -> Vec<ProviderInfo> {
  let mut list: Vec<ProviderInfo> = builtin_provider_specs()
    .into_iter()
    .map(|p| p.info)
    .collect();
  if let Ok(guard) = custom_registry().read() {
    list.extend(guard.iter().map(|p| p.info.clone()));
  }
  list
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationDecision {
  AllowBlank,
  AllowHttps,
  ExternalGoogleOAuth,
  Deny,
}

pub fn host_matches(host: &str, domain: &str) -> bool {
  if host.eq_ignore_ascii_case(domain) {
    return true;
  }
  let suffix = format!(".{}", domain.to_ascii_lowercase());
  host.to_ascii_lowercase().ends_with(&suffix)
}

pub(crate) const EMBEDDED_WIDGET_HOSTS: &[&str] = &[
  "challenges.cloudflare.com",
  "turnstile.cloudflare.com",
  "hcaptcha.com",
  "recaptcha.net",
  "recaptcha.google.com",
  "gstatic.com",
  "fbsbx.com",
  "arkoselabs.com",
  "funcaptcha.com",
  "friendlycaptcha.com",
  "geetest.com",
  "captcha-delivery.com",
  "firebaseapp.com",
  "stripe.com",
  "stripecdn.com",
];

fn is_embedded_widget_url(url: &Url, host: &str) -> bool {
  if EMBEDDED_WIDGET_HOSTS.iter().any(|allowed| host_matches(host, allowed)) {
    return true;
  }
  (host.eq_ignore_ascii_case("www.google.com") || host.eq_ignore_ascii_case("google.com"))
    && url.path().starts_with("/recaptcha")
}

pub fn classify_top_level_url(spec: &ProviderSpec, url: &Url, allow_blank: bool) -> NavigationDecision {
  let raw = url.as_str();
  if raw == "about:srcdoc"
    || raw.starts_with("blob:https://")
    || raw.starts_with("blob:null/")
  {
    return NavigationDecision::AllowBlank;
  }
  if allow_blank && raw == "about:blank" {
    return NavigationDecision::AllowBlank;
  }
  if url.scheme() != "https" {
    return NavigationDecision::Deny;
  }
  let Some(host) = url.host_str() else {
    return NavigationDecision::Deny;
  };
  if host_matches(host, "accounts.google.com") {
    return NavigationDecision::ExternalGoogleOAuth;
  }
  if spec
    .allowed_hosts
    .iter()
    .any(|allowed| allowed == "*" || host_matches(host, allowed))
    || is_embedded_widget_url(url, host)
  {
    NavigationDecision::AllowHttps
  } else {
    NavigationDecision::Deny
  }
}

pub fn is_verified_callback_origin(spec: &ProviderSpec, url: &Url) -> bool {
  if url.scheme() != "https" {
    return false;
  }
  let origin = url.origin().ascii_serialization();
  spec
    .info
    .callback_origins
    .iter()
    .any(|allowed| allowed.eq_ignore_ascii_case(&origin))
}
