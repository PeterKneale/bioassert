//! CLI tests per resource family; each family keeps its fixtures in its own `data/` directory.

#[path = "../common/mod.rs"]
mod common;

mod bam;
mod fasta;
mod fastq;
mod file;
mod text;
mod vcf;
