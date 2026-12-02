//! VCF metric executors, reading plain or bgzipped VCF through `noodles-vcf` (see `specs/vcf.md`).

pub mod functions;

mod contig;
mod count;
mod header;

use crate::core::FileError;
pub use contig::{VcfContigFieldExecutor, VcfContigPresentExecutor, VcfContigsExecutor};
pub use count::VcfCountExecutor;
pub use header::{VcfHeaderFieldExecutor, VcfHeaderPresentExecutor, VcfHeaderSampleCountExecutor};
use std::io;
use std::path::Path;

/// An ERROR naming what the header lacks, e.g. `contig chrM has no length`.
fn field_error(file: &Path, message: String) -> FileError {
    FileError::new(file, io::Error::new(io::ErrorKind::InvalidInput, message))
}

mod suggest;
pub use suggest::VcfProvider;

/// This family's executors in dispatch order.
pub(super) const EXECUTORS: &[super::Dispatch] = &[
    super::try_executor::<VcfCountExecutor>,
    super::try_executor::<VcfHeaderPresentExecutor>,
    super::try_executor::<VcfHeaderSampleCountExecutor>,
    super::try_executor::<VcfHeaderFieldExecutor>,
    super::try_executor::<VcfContigsExecutor>,
    super::try_executor::<VcfContigPresentExecutor>,
    super::try_executor::<VcfContigFieldExecutor>,
];
