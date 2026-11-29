//! Tag runtime contribution entrypoint (supported by the runtime).

use extension_core::{catalog, lyrics, tags};

pub type Result<T> = std::result::Result<T, catalog::ProviderError>;

pub trait TagRuntimeContributionExtension: Send + Sync + 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn init(&mut self) -> Result<()> {
        Ok(())
    }

    fn search_candidates(
        &mut self,
        contribution_id: String,
        query: tags::TagScrapeQuery,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<tags::TagCandidatePage>;

    fn resolve_candidate(
        &mut self,
        contribution_id: String,
        query: tags::TagScrapeQuery,
        candidate_id: String,
    ) -> Result<tags::ResolvedTagPatch>;
}

static mut EXTENSION: Option<Box<dyn TagRuntimeContributionExtension>> = None;

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn TagRuntimeContributionExtension>) {
    unsafe { EXTENSION = Some((build_extension)()) }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn extension_mut() -> Option<&'static mut dyn TagRuntimeContributionExtension> {
    #[expect(static_mut_refs)]
    unsafe {
        EXTENSION.as_deref_mut()
    }
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub mod wasm32;
