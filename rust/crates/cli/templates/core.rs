use extension_sdk::music_provider::*;

extension_sdk::register_music_provider_extension!(Source);

struct Source;

impl MusicProvider for Source {
    fn new() -> Self {
        Self
    }

    fn definition(
        &mut self,
        contribution_id: String,
        _locale: Option<String>,
    ) -> Result<Definition, ProviderError> {
        Ok(Definition {
            contribution_id,
            provider_domain: "{{name}}".into(),
            display_name: "{{name}}".into(),
            description: Some(
                "Implement this source's configuration and music capabilities.".into(),
            ),
            version: "0.1.0".into(),
            supports_multi_instance: true,
            catalog_scope: CatalogScope::InstancePrivate,
            access_scope: AccessScope::UserPrivate,
            setup_schema_version: 1,
            icon_ref: None,
            icon_svg: None,
            strings: vec![],
            capabilities: Capabilities::default(),
            supports_setup: false,
            credential_operations: vec![],
        })
    }

    fn configuration_form(
        &mut self,
        _context: &RequestContext,
        _contribution_id: String,
        existing: Option<InstanceConfig>,
    ) -> Result<PublicForm, ProviderError> {
        Ok(PublicForm { fields: vec![], public_config: existing.map_or_else(|| "{}".into(), |instance| instance.public_config) })
    }

    fn prepare(
        &mut self,
        _context: &RequestContext,
        _request: PrepareRequest,
    ) -> Result<PreparedConfiguration, ProviderError> {
        Err(not_supported("configuration: implement Source::prepare"))
    }

    fn create_runtime(
        &mut self,
        _context: &RequestContext,
        _snapshot: InstanceSnapshot,
    ) -> Result<Box<dyn Runtime>, ProviderError> {
        Err(not_supported("playback: implement Source::create_runtime"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_does_not_advertise_unimplemented_features() {
        let definition = Source::new().definition("source".into(), None).unwrap();
        assert!(!definition.supports_setup);
        assert!(definition.capabilities.stream_resolve.is_empty());
    }
}
