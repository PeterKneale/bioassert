//! Resource families, one module per resource type. Each owns its metric executors and, for the
//! file formats, its suggest provider. [`FAMILIES`] is the dispatch order, broadest first.

pub mod bam;
pub mod delimited;
pub mod fasta;
pub mod fastq;
pub mod file;
pub mod text;
pub mod vcf;

use crate::core::{AssertionExecutionResult, AssertionExecutor, AssertionRequest, BioAssertError};
use crate::suggest::SuggestionProvider;

/// Tries one executor; `None` when it does not recognise the metric.
type Dispatch =
    fn(&str, &AssertionRequest) -> Option<Result<AssertionExecutionResult, BioAssertError>>;

fn try_executor<E: AssertionExecutor>(
    metric: &str,
    request: &AssertionRequest,
) -> Option<Result<AssertionExecutionResult, BioAssertError>> {
    E::try_parse(metric).map(|executor| executor.execute(request))
}

const FAMILIES: &[&[Dispatch]] = &[
    file::EXECUTORS,
    delimited::EXECUTORS,
    bam::EXECUTORS,
    fasta::EXECUTORS,
    fastq::EXECUTORS,
    vcf::EXECUTORS,
    text::EXECUTORS,
];

/// Runs the first executor, in family order, that recognises `metric`; `None` when none does.
pub fn dispatch(
    metric: &str,
    request: &AssertionRequest,
) -> Option<Result<AssertionExecutionResult, BioAssertError>> {
    FAMILIES
        .iter()
        .flat_map(|family| family.iter())
        .find_map(|run| run(metric, request))
}

/// The suggest providers in the same family order as [`dispatch`], so suggested files and
/// run-time dispatch agree on precedence.
pub fn providers() -> Vec<Box<dyn SuggestionProvider>> {
    vec![
        Box::new(file::FileProvider),
        Box::new(delimited::DelimitedProvider),
        Box::new(bam::BamProvider),
        Box::new(fasta::FastaProvider),
        Box::new(fastq::FastqProvider),
        Box::new(vcf::VcfProvider),
    ]
}
