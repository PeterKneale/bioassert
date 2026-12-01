use crate::core::FileError;
use noodles::vcf;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// What one streaming pass over a VCF file found. Never holds record data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VcfScan {
    pub records: u64,
}

thread_local! {
    static SCAN_CACHE: RefCell<HashMap<PathBuf, Rc<VcfScan>>> = RefCell::new(HashMap::new());
    static HEADER_CACHE: RefCell<HashMap<PathBuf, Rc<vcf::Header>>> = RefCell::new(HashMap::new());
}

/// Reads only the header, caching it per path, so header metrics never stream the records.
pub fn read_header(file: &Path) -> Result<Rc<vcf::Header>, FileError> {
    if let Some(header) = HEADER_CACHE.with(|cache| cache.borrow().get(file).cloned()) {
        return Ok(header);
    }
    let header = Rc::new(
        open(file)?
            .read_header()
            .map_err(|e| invalid(file, format!("invalid VCF header: {e}")))?,
    );
    HEADER_CACHE.with(|cache| {
        cache
            .borrow_mut()
            .insert(file.to_path_buf(), Rc::clone(&header))
    });
    Ok(header)
}

pub fn info_present(header: &vcf::Header, id: &str) -> bool {
    header.infos().contains_key(id)
}

pub fn format_present(header: &vcf::Header, id: &str) -> bool {
    header.formats().contains_key(id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Info,
    Format,
}

impl Section {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Format => "FORMAT",
        }
    }
}

/// A declared INFO or FORMAT definition, each field rendered as written in the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definition {
    pub number: String,
    pub ty: String,
    pub description: String,
    pub source: Option<String>,
    pub version: Option<String>,
}

pub fn definition(header: &vcf::Header, section: Section, id: &str) -> Option<Definition> {
    match section {
        Section::Info => header.infos().get(id).map(|info| Definition {
            number: info_number(info.number()),
            ty: info.ty().to_string(),
            description: info.description().to_string(),
            source: info.other_fields().get("Source").cloned(),
            version: info.other_fields().get("Version").cloned(),
        }),
        Section::Format => header.formats().get(id).map(|format| Definition {
            number: format_number(format.number()),
            ty: format.ty().to_string(),
            description: format.description().to_string(),
            source: None,
            version: None,
        }),
    }
}

// noodles has no `Display` for `Number`; these mirror the tokens its header writer emits.
fn info_number(number: vcf::header::record::value::map::info::Number) -> String {
    use vcf::header::record::value::map::info::Number;
    match number {
        Number::Count(n) => n.to_string(),
        Number::AlternateBases => "A".into(),
        Number::ReferenceAlternateBases => "R".into(),
        Number::Samples => "G".into(),
        Number::Unknown => ".".into(),
    }
}

fn format_number(number: vcf::header::record::value::map::format::Number) -> String {
    use vcf::header::record::value::map::format::Number;
    match number {
        Number::Count(n) => n.to_string(),
        Number::AlternateBases => "A".into(),
        Number::ReferenceAlternateBases => "R".into(),
        Number::Samples => "G".into(),
        Number::LocalAlternateBases => "LA".into(),
        Number::LocalReferenceAlternateBases => "LR".into(),
        Number::LocalSamples => "LG".into(),
        Number::Ploidy => "P".into(),
        Number::BaseModifications => "M".into(),
        Number::Unknown => ".".into(),
    }
}

pub fn format_ids(header: &vcf::Header) -> impl Iterator<Item = &str> {
    header.formats().keys().map(String::as_str)
}

pub fn sample_count(header: &vcf::Header) -> u64 {
    header.sample_names().len() as u64
}

/// Streams a VCF file once and caches the summary per path. Compression is chosen by noodles
/// from the extension (`.gz`/`.bgz` is bgzf).
pub fn scan(file: &Path) -> Result<Rc<VcfScan>, FileError> {
    if let Some(scan) = SCAN_CACHE.with(|cache| cache.borrow().get(file).cloned()) {
        return Ok(scan);
    }
    let scan = Rc::new(count(&mut open(file)?).map_err(|reason| invalid(file, reason))?);
    SCAN_CACHE.with(|cache| {
        cache
            .borrow_mut()
            .insert(file.to_path_buf(), Rc::clone(&scan))
    });
    Ok(scan)
}

fn open(file: &Path) -> Result<vcf::io::Reader<Box<dyn BufRead>>, FileError> {
    vcf::io::reader::Builder::default()
        .build_from_path(file)
        .map_err(|e| FileError::new(file, e))
}

fn invalid(file: &Path, reason: String) -> FileError {
    FileError::new(file, io::Error::new(io::ErrorKind::InvalidData, reason))
}

fn count<R: BufRead>(reader: &mut vcf::io::Reader<R>) -> Result<VcfScan, String> {
    reader
        .read_header()
        .map_err(|e| format!("invalid VCF header: {e}"))?;
    let mut record = vcf::Record::default();
    let mut scan = VcfScan::default();
    loop {
        match reader.read_record(&mut record) {
            Ok(0) => return Ok(scan),
            Ok(_) => scan.records += 1,
            Err(e) => return Err(format!("record {}: {e}", scan.records)),
        }
    }
}
