use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthScheme {
    None,
    UsernamePassword,
    ApiToken,
    Cookie,
    OAuth2AuthorizationCode,
    OAuth2AuthorizationCodePkce,
    OAuth2DeviceCode,
    QrPolling,
    ProviderOpaque,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AccountSummary {
    pub account_subject: Option<String>,
    pub account_display_name: Option<String>,
    pub granted_scopes: Vec<String>,
    pub expires_at_ms: Option<i64>,
    pub refresh_after_ms: Option<i64>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthArtifact {
    pub scheme: AuthScheme,
    pub secret: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialEnvelope {
    pub generation: u64,
    pub scheme: AuthScheme,
    pub secret: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatedCredential {
    pub credential: CredentialEnvelope,
    pub summary: AccountSummary,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialReplacement {
    pub expected_generation: u64,
    pub scheme: AuthScheme,
    pub secret: Vec<u8>,
    pub summary: AccountSummary,
}
