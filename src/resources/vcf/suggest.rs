use crate::core::BioAssertError;
use crate::resources::vcf::functions::{
    contig_count, contigs_length, format_ids, read_header, sample_count, scan,
};
use crate::suggest::Suggestion;
use crate::suggest::SuggestionProvider;
use crate::suggest::suggestion::band;
use std::path::Path;

/// Suggests the default checks for a VCF file (`.vcf`, `.vcf.gz`, `.vcf.bgz`): the sample count,
/// each FORMAT declaration and the contig count and summed length pinned, and a +/- 50% band on
/// the record count. INFO IDs are not
/// suggested, since an annotated file declares dozens.
pub struct VcfProvider;

impl SuggestionProvider for VcfProvider {
    fn name(&self) -> &'static str {
        "vcf"
    }

    fn handles(&self, path: &Path) -> bool {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        [".vcf", ".vcf.gz", ".vcf.bgz"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
    }

    fn suggest(&self, path: &Path) -> Result<Vec<Suggestion>, BioAssertError> {
        let resource = path.to_string_lossy();
        let header = read_header(path)?;
        let records = scan(path)?.records;
        let mut suggestions = vec![Suggestion::new(
            resource.as_ref(),
            "vcf.header.samples.count",
            "eq",
            sample_count(&header).to_string(),
            Some("sample columns"),
        )];
        let mut first = true;
        for id in format_ids(&header).filter(|id| is_metric_segment(id)) {
            suggestions.push(Suggestion::new(
                resource.as_ref(),
                format!("vcf.header.format.{id}.present"),
                "eq",
                "true",
                first.then_some("FORMAT fields declared"),
            ));
            first = false;
        }
        let (lower, upper) = band(records);
        suggestions.extend([
            Suggestion::new(
                resource.as_ref(),
                "vcf.records.count",
                "gte",
                lower.to_string(),
                Some(&format!("record count within +/- 50% of {records}")),
            ),
            Suggestion::new(
                resource.as_ref(),
                "vcf.records.count",
                "lte",
                upper.to_string(),
                None,
            ),
            Suggestion::new(
                resource.as_ref(),
                "vcf.header.contigs.count",
                "eq",
                contig_count(&header).to_string(),
                Some("the reference contigs are a schema"),
            ),
        ]);
        if let Ok(length) = contigs_length(&header) {
            suggestions.push(Suggestion::new(
                resource.as_ref(),
                "vcf.header.contigs.length",
                "eq",
                length.to_string(),
                None,
            ));
        }
        Ok(suggestions)
    }
}

/// Mirrors the grammar's `identifier` rule, so an ID that could not be parsed back is skipped.
fn is_metric_segment(id: &str) -> bool {
    let mut bytes = id.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
