//! VCF metric executors, reading plain or bgzipped VCF through `noodles-vcf` (see `specs/vcf.md`).

pub mod functions;

mod contig;
mod count;
mod header;

use crate::core::FileError;
pub use contig::{VcfContigFieldExecutor, VcfContigPresentExecutor, VcfContigsExecutor};
pub use count::VcfCountExecutor;
use std::io;
use std::path::Path;

/// An ERROR naming what the header lacks, e.g. `contig chrM has no length`.
fn field_error(file: &Path, message: String) -> FileError {
    FileError::new(file, io::Error::new(io::ErrorKind::InvalidInput, message))
}

pub use header::{VcfHeaderFieldExecutor, VcfHeaderPresentExecutor, VcfHeaderSampleCountExecutor};
