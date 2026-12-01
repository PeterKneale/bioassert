//! VCF metric executors, reading plain or bgzipped VCF through `noodles-vcf` (see `specs/vcf.md`).

pub mod functions;

mod count;
mod header;

pub use count::VcfCountExecutor;
pub use header::{VcfHeaderFieldExecutor, VcfHeaderPresentExecutor, VcfHeaderSampleCountExecutor};
