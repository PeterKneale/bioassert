use crate::core::BioAssertError;
use crate::suggest::Suggestion;
use std::path::Path;

/// A source of suggested assertions for one resource family. There is one provider per family
/// (not per executor): the provider reads the file once and emits the family's whole default
/// set, tagging each suggestion with its full metric string so the writer can group by prefix.
pub trait SuggestionProvider {
    /// A short stable name for the family, used in warning messages.
    fn name(&self) -> &'static str;

    /// Whether this provider applies to `path`. The format providers decide purely from the
    /// extension; [`FileProvider`](crate::resources::file::FileProvider) handles any path.
    fn handles(&self, path: &Path) -> bool;

    /// Computes the family's suggestions for `path`. Called only when [`handles`] is true. An
    /// `Err` means the file matched the family but its properties could not be read (e.g. a
    /// `.bam` that does not parse); the orchestrator records it as a warning and continues.
    ///
    /// [`handles`]: SuggestionProvider::handles
    fn suggest(&self, path: &Path) -> Result<Vec<Suggestion>, BioAssertError>;
}

/// The lowercased file extension, e.g. `Some("tsv")` for `reads.TSV`. `None` when the path has
/// no extension. Used by the format providers to decide which family handles a file.
pub(crate) fn extension(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_lowercase())
}
