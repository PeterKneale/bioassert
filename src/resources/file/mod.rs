pub(crate) mod compression;
mod contents;
mod empty;
pub(crate) mod exists;
mod lines;
pub(crate) mod size;
pub use compression::{FileCompressedExecutor, FileCompressionExecutor};
pub use contents::FileContentsExecutor;
pub use empty::FileEmptyExecutor;
pub use exists::FileExistsExecutor;
pub use lines::FileLinesExecutor;
pub use size::FileSizeExecutor;

mod suggest;
pub use suggest::FileProvider;

/// This family's executors in dispatch order.
pub(super) const EXECUTORS: &[super::Dispatch] = &[
    super::try_executor::<FileExistsExecutor>,
    super::try_executor::<FileSizeExecutor>,
    super::try_executor::<FileEmptyExecutor>,
    super::try_executor::<FileLinesExecutor>,
    super::try_executor::<FileContentsExecutor>,
    super::try_executor::<FileCompressionExecutor>,
    super::try_executor::<FileCompressedExecutor>,
];
