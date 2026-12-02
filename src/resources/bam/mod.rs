//! BAM header metric executors. Each `bam.header.*` metric reads the SAM header of a BAM
//! file (parsed once and cached, see [`functions::read_header`]) and asserts a count, a
//! read-group or program (`@PG`) tag value, a presence flag, or an `@HD` field. The
//! `bam.header.*` namespace leaves room for future record-level metrics (e.g. `bam.records.*`).

pub mod functions;

mod count;
mod header;
mod program;
mod read_group;

pub use count::BamCountExecutor;
pub use header::BamHeaderFieldExecutor;
pub use program::{BamProgramPresentExecutor, BamProgramTagExecutor};
pub use read_group::{BamReadGroupPresentExecutor, BamReadGroupTagExecutor};

mod suggest;
pub use suggest::BamProvider;

/// This family's executors in dispatch order.
pub(super) const EXECUTORS: &[super::Dispatch] = &[
    super::try_executor::<BamCountExecutor>,
    super::try_executor::<BamHeaderFieldExecutor>,
    super::try_executor::<BamReadGroupPresentExecutor>,
    super::try_executor::<BamReadGroupTagExecutor>,
    super::try_executor::<BamProgramPresentExecutor>,
    super::try_executor::<BamProgramTagExecutor>,
];
