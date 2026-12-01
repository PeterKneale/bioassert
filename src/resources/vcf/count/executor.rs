use crate::core::{
    AssertionExecutionResult, AssertionExecutor, AssertionRequest, BioAssertError, Value,
};
use crate::resources::vcf::functions;

/// Counts data records (`vcf.records.count`). A file that does not parse is an error.
pub struct VcfCountExecutor;

impl AssertionExecutor for VcfCountExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        (metric == "vcf.records.count").then_some(Self)
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let expected = Value::from_integer(&request.expected)?;
        let actual = Value::IntegerValue(functions::scan(request.path())?.records);
        let success = request.comparator.compare(&actual, &expected);
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}
