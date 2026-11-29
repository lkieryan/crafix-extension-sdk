use super::super::__bindings::crafix::music_provider::credentials as wit;
use super::super::types::credentials as api;

impl From<api::AuthScheme> for wit::AuthScheme {
    fn from(value: api::AuthScheme) -> Self {
        match value {
            api::AuthScheme::None => Self::None,
            api::AuthScheme::UsernamePassword => Self::UsernamePassword,
            api::AuthScheme::ApiToken => Self::ApiToken,
            api::AuthScheme::Cookie => Self::Cookie,
            api::AuthScheme::OAuth2AuthorizationCode => Self::Oauth2AuthorizationCode,
            api::AuthScheme::OAuth2AuthorizationCodePkce => Self::Oauth2AuthorizationCodePkce,
            api::AuthScheme::OAuth2DeviceCode => Self::Oauth2DeviceCode,
            api::AuthScheme::QrPolling => Self::QrPolling,
            api::AuthScheme::ProviderOpaque => Self::ProviderOpaque,
        }
    }
}

impl From<wit::AuthScheme> for api::AuthScheme {
    fn from(value: wit::AuthScheme) -> Self {
        match value {
            wit::AuthScheme::None => Self::None,
            wit::AuthScheme::UsernamePassword => Self::UsernamePassword,
            wit::AuthScheme::ApiToken => Self::ApiToken,
            wit::AuthScheme::Cookie => Self::Cookie,
            wit::AuthScheme::Oauth2AuthorizationCode => Self::OAuth2AuthorizationCode,
            wit::AuthScheme::Oauth2AuthorizationCodePkce => Self::OAuth2AuthorizationCodePkce,
            wit::AuthScheme::Oauth2DeviceCode => Self::OAuth2DeviceCode,
            wit::AuthScheme::QrPolling => Self::QrPolling,
            wit::AuthScheme::ProviderOpaque => Self::ProviderOpaque,
        }
    }
}

impl From<api::AccountSummary> for wit::AccountSummary {
    fn from(value: api::AccountSummary) -> Self {
        Self {
            account_subject: value.account_subject,
            account_display_name: value.account_display_name,
            granted_scopes: value.granted_scopes,
            expires_at_ms: value.expires_at_ms,
            refresh_after_ms: value.refresh_after_ms,
        }
    }
}

impl From<wit::AccountSummary> for api::AccountSummary {
    fn from(value: wit::AccountSummary) -> Self {
        Self {
            account_subject: value.account_subject,
            account_display_name: value.account_display_name,
            granted_scopes: value.granted_scopes,
            expires_at_ms: value.expires_at_ms,
            refresh_after_ms: value.refresh_after_ms,
        }
    }
}

impl From<api::AuthArtifact> for wit::AuthArtifact {
    fn from(value: api::AuthArtifact) -> Self {
        Self {
            scheme: value.scheme.into(),
            secret: value.secret,
        }
    }
}

impl From<wit::AuthArtifact> for api::AuthArtifact {
    fn from(value: wit::AuthArtifact) -> Self {
        Self {
            scheme: value.scheme.into(),
            secret: value.secret,
        }
    }
}

impl From<api::CredentialEnvelope> for wit::CredentialEnvelope {
    fn from(value: api::CredentialEnvelope) -> Self {
        Self {
            generation: value.generation,
            scheme: value.scheme.into(),
            secret: value.secret,
        }
    }
}

impl From<wit::CredentialEnvelope> for api::CredentialEnvelope {
    fn from(value: wit::CredentialEnvelope) -> Self {
        Self {
            generation: value.generation,
            scheme: value.scheme.into(),
            secret: value.secret,
        }
    }
}

impl From<api::ValidatedCredential> for wit::ValidatedCredential {
    fn from(value: api::ValidatedCredential) -> Self {
        Self {
            credential: value.credential.into(),
            summary: value.summary.into(),
        }
    }
}

impl From<wit::ValidatedCredential> for api::ValidatedCredential {
    fn from(value: wit::ValidatedCredential) -> Self {
        Self {
            credential: value.credential.into(),
            summary: value.summary.into(),
        }
    }
}

impl From<api::CredentialReplacement> for wit::CredentialReplacement {
    fn from(value: api::CredentialReplacement) -> Self {
        Self {
            expected_generation: value.expected_generation,
            scheme: value.scheme.into(),
            secret: value.secret,
            summary: value.summary.into(),
        }
    }
}

impl From<wit::CredentialReplacement> for api::CredentialReplacement {
    fn from(value: wit::CredentialReplacement) -> Self {
        Self {
            expected_generation: value.expected_generation,
            scheme: value.scheme.into(),
            secret: value.secret,
            summary: value.summary.into(),
        }
    }
}
