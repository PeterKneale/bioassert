use crate::core::{
    AssertionExecutionResult, AssertionExecutor, AssertionRequest, BioAssertError, Value,
};
use crate::core::{FileError, strip_quotes};
use crate::vcf::functions::{self, Section};
use std::io;

/// Whether the header declares an ID: `vcf.header.{info,format}.<ID>.present`. IDs are
/// case-sensitive and an undeclared ID is `false`, never an error.
pub struct VcfHeaderPresentExecutor {
    kind: Kind,
    id: String,
}

#[derive(Clone, Copy)]
enum Kind {
    Info,
    Format,
}

impl AssertionExecutor for VcfHeaderPresentExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        let parts: Vec<&str> = metric.split('.').collect();
        let (kind, id) = match parts.as_slice() {
            ["vcf", "header", "info", id, "present"] => (Kind::Info, id),
            ["vcf", "header", "format", id, "present"] => (Kind::Format, id),
            _ => return None,
        };
        Some(Self {
            kind,
            id: id.to_string(),
        })
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let expected = Value::from_boolean(&request.expected)?;
        let header = functions::read_header(request.path())?;
        let present = match self.kind {
            Kind::Info => functions::info_present(&header, &self.id),
            Kind::Format => functions::format_present(&header, &self.id),
        };
        let actual = Value::BooleanValue(present);
        let success = request.comparator.compare(&actual, &expected);
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}

/// Counts the sample columns on the `#CHROM` line (`vcf.header.samples.count`).
pub struct VcfHeaderSampleCountExecutor;

impl AssertionExecutor for VcfHeaderSampleCountExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        (metric == "vcf.header.samples.count").then_some(Self)
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let expected = Value::from_integer(&request.expected)?;
        let header = functions::read_header(request.path())?;
        let actual = Value::IntegerValue(functions::sample_count(&header));
        let success = request.comparator.compare(&actual, &expected);
        Ok(AssertionExecutionResult {
            success,
            actual,
            detail: None,
        })
    }
}

/// A declared definition field: `vcf.header.{info,format}.<ID>.{number,type,description}` and
/// `vcf.header.info.<ID>.{source,version}`, compared as a string. An undeclared ID is an error.
pub struct VcfHeaderFieldExecutor {
    section: Section,
    id: String,
    field: Field,
}

#[derive(Clone, Copy)]
enum Field {
    Number,
    Type,
    Description,
    Source,
    Version,
}

impl AssertionExecutor for VcfHeaderFieldExecutor {
    fn try_parse(metric: &str) -> Option<Self> {
        let parts: Vec<&str> = metric.split('.').collect();
        let ["vcf", "header", section, id, field] = parts.as_slice() else {
            return None;
        };
        let section = match *section {
            "info" => Section::Info,
            "format" => Section::Format,
            _ => return None,
        };
        let field = match (section, *field) {
            (_, "number") => Field::Number,
            (_, "type") => Field::Type,
            (_, "description") => Field::Description,
            (Section::Info, "source") => Field::Source,
            (Section::Info, "version") => Field::Version,
            _ => return None,
        };
        Some(Self {
            section,
            id: id.to_string(),
            field,
        })
    }

    fn execute(
        self,
        request: &AssertionRequest,
    ) -> Result<AssertionExecutionResult, BioAssertError> {
        let header = functions::read_header(request.path())?;
        let label = self.section.label();
        let missing = |message: String| field_error(request.path(), message);
        let definition = functions::definition(&header, self.section, &self.id)
            .ok_or_else(|| missing(format!("{label} {} is not declared", self.id)))?;
        let actual = match self.field {
            Field::Number => definition.number,
            Field::Type => definition.ty,
            Field::Description => definition.description,
            Field::Source => definition
                .source
                .ok_or_else(|| missing(format!("{label} {} has no Source", self.id)))?,
            Field::Version => definition
                .version
                .ok_or_else(|| missing(format!("{label} {} has no Version", self.id)))?,
        };
        let success = request
            .comparator
            .compare_string(&actual, strip_quotes(&request.expected))?;
        Ok(AssertionExecutionResult {
            success,
            actual: Value::StringValue(actual),
            detail: None,
        })
    }
}

fn field_error(file: &std::path::Path, message: String) -> FileError {
    FileError::new(file, io::Error::new(io::ErrorKind::InvalidInput, message))
}
