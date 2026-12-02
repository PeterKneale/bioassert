use crate::core::{
    AssertionExecutionResult, AssertionExecutor, AssertionRequest, BioAssertError, Value,
    strip_quotes,
};
use crate::resources::vcf::field_error;
use crate::resources::vcf::functions::{self, ContigRef};

/// Whole-header contig metrics: `vcf.header.contigs.count` and `vcf.header.contigs.length`.
pub struct VcfContigsExecutor {
    length: bool,
}

impl AssertionExecutor for VcfContigsExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        match metric {
            "vcf.header.contigs.count" => Some(Self { length: false }),
            "vcf.header.contigs.length" => Some(Self { length: true }),
            _ => None,
        }
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let expected = Value::from_integer(&request.expected)?;
        let header = functions::read_header(request.path())?;
        let value = if self.length {
            functions::contigs_length(&header)
                .map_err(|message| field_error(request.path(), message))?
        } else {
            functions::contig_count(&header)
        };
        let actual = Value::IntegerValue(value);
        let success = request.comparator.compare(&actual, &expected);
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}

/// Whether a `##contig` line declares an ID: `vcf.header.contig.<ID>.present`. Never errors on
/// absence.
pub struct VcfContigPresentExecutor {
    id: String,
}

impl AssertionExecutor for VcfContigPresentExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        let parts: Vec<&str> = metric.split('.').collect();
        match parts.as_slice() {
            ["vcf", "header", "contig", id, "present"] => Some(Self { id: id.to_string() }),
            _ => None,
        }
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let expected = Value::from_boolean(&request.expected)?;
        let header = functions::read_header(request.path())?;
        let actual = Value::BooleanValue(functions::contig_present(&header, &self.id));
        let success = request.comparator.compare(&actual, &expected);
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}

/// A declared contig field, by ID (`vcf.header.contig.<ID>.{length,md5,url,assembly}`) or by
/// 0-based position (`vcf.header.contigs.<n>.{id,length}`); `length` is compared as an integer
/// and the rest as strings. A missing contig, or a line without the key, is an error.
pub struct VcfContigFieldExecutor {
    target: Target,
    field: Field,
}

enum Target {
    Id(String),
    Index(usize),
}

#[derive(Clone, Copy)]
enum Field {
    Id,
    Length,
    Md5,
    Url,
    Assembly,
}

impl AssertionExecutor for VcfContigFieldExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        let parts: Vec<&str> = metric.split('.').collect();
        let (target, field) = match parts.as_slice() {
            ["vcf", "header", "contig", id, field] => {
                let field = match *field {
                    "length" => Field::Length,
                    "md5" => Field::Md5,
                    "url" => Field::Url,
                    "assembly" => Field::Assembly,
                    _ => return None,
                };
                (Target::Id(id.to_string()), field)
            }
            ["vcf", "header", "contigs", n, field] => {
                let field = match *field {
                    "id" => Field::Id,
                    "length" => Field::Length,
                    _ => return None,
                };
                (Target::Index(n.parse().ok()?), field)
            }
            _ => return None,
        };
        Some(Self { target, field })
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let header = functions::read_header(request.path())?;
        let missing = |message: String| field_error(request.path(), message);
        let contig = match &self.target {
            Target::Id(id) => functions::contig(&header, ContigRef::Id(id))
                .ok_or_else(|| missing(format!("contig {id} is not declared")))?,
            Target::Index(n) => functions::contig(&header, ContigRef::Index(*n))
                .ok_or_else(|| missing(format!("contig {n} not found")))?,
        };
        let has_no = |key: &str| missing(format!("contig {} has no {key}", contig.id));
        let (actual, success) = match self.field {
            Field::Length => {
                let expected = Value::from_integer(&request.expected)?;
                let actual = Value::IntegerValue(contig.length.ok_or_else(|| has_no("length"))?);
                let success = request.comparator.compare(&actual, &expected);
                (actual, success)
            }
            Field::Id | Field::Md5 | Field::Url | Field::Assembly => {
                let value = match self.field {
                    Field::Md5 => contig.md5.clone().ok_or_else(|| has_no("md5"))?,
                    Field::Url => contig.url.clone().ok_or_else(|| has_no("URL"))?,
                    Field::Assembly => contig.assembly.clone().ok_or_else(|| has_no("assembly"))?,
                    _ => contig.id.clone(),
                };
                let success = request
                    .comparator
                    .compare_string(&value, strip_quotes(&request.expected))?;
                (Value::StringValue(value), success)
            }
        };
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}
