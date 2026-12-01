mod cell;
mod column_all;
pub(crate) mod column_count;
pub(crate) mod functions;
pub(crate) mod line_count;
pub use cell::DelimitedCellExecutor;
pub use column_all::DelimitedColumnAllExecutor;
pub use column_count::DelimitedColumnCountExecutor;
pub use line_count::DelimitedLineCountExecutor;

mod suggest;
pub use suggest::DelimitedProvider;

/// This family's executors in dispatch order.
pub(super) const EXECUTORS: &[super::Dispatch] = &[
    super::try_executor::<DelimitedColumnCountExecutor>,
    super::try_executor::<DelimitedLineCountExecutor>,
    super::try_executor::<DelimitedCellExecutor>,
    super::try_executor::<DelimitedColumnAllExecutor>,
];
