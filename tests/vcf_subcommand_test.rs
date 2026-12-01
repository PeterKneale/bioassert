use insta::assert_snapshot;
use std::process::{Command, Output};

fn exec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bioassert"))
        .arg("--color=never")
        .args(args)
        .output()
        .expect("failed to run bioassert")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn records_count_on_plain_vcf_passes() {
    let output = exec(&["assert", "tests/data/sample.vcf vcf.records.count eq 5"]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
    assert!(stdout(&output).contains("PASS."));
}

#[test]
fn records_count_on_bgzf_vcf_passes() {
    let output = exec(&["assert", "tests/data/sample.vcf.gz vcf.records.count eq 5"]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
}

#[test]
fn records_count_on_header_only_vcf_is_zero() {
    let output = exec(&[
        "assert",
        "tests/data/header_only.vcf vcf.records.count gt 0",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("got 0"),
        "stdout: {}",
        stdout(&output)
    );
}

fn assert_errors_with(assertion: &str, message: &str) {
    let output = exec(&["assert", assertion]);
    assert_eq!(output.status.code(), Some(2), "stdout: {}", stdout(&output));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "stderr: {stderr}");
}

#[test]
fn records_count_errors_on_malformed_record() {
    assert_errors_with(
        "tests/data/malformed_record.vcf vcf.records.count gt 0",
        "ERROR. tests/data/malformed_record.vcf: record 2: unexpected EOL",
    );
}

#[test]
fn records_count_errors_on_non_vcf() {
    assert_errors_with(
        "tests/data/example.tsv vcf.records.count gt 0",
        "ERROR. tests/data/example.tsv: invalid VCF header: empty input",
    );
}

#[test]
fn records_count_errors_on_truncated_bgzf() {
    assert_errors_with(
        "tests/data/truncated.vcf.gz vcf.records.count gt 0",
        "ERROR. tests/data/truncated.vcf.gz: record ",
    );
}

#[test]
fn records_count_errors_on_plain_gzip() {
    assert_errors_with(
        "tests/data/plain.txt.gz vcf.records.count gt 0",
        "ERROR. tests/data/plain.txt.gz: invalid VCF header",
    );
}

#[test]
fn records_count_errors_on_missing_file() {
    assert_errors_with(
        "tests/data/missing.vcf vcf.records.count gt 0",
        "ERROR. tests/data/missing.vcf:",
    );
}

fn assert_passes(assertion: &str) {
    let output = exec(&["assert", assertion]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
    assert!(
        stdout(&output).contains("PASS."),
        "stdout: {}",
        stdout(&output)
    );
}

#[test]
fn info_present_for_declared_id() {
    assert_passes("tests/data/sample.vcf vcf.header.info.DP.present eq true");
}

#[test]
fn info_present_is_false_for_undeclared_id() {
    let output = exec(&[
        "assert",
        "tests/data/sample.vcf vcf.header.info.CSQ.present eq true",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("got false"),
        "stdout: {}",
        stdout(&output)
    );
}

#[test]
fn info_present_is_case_sensitive() {
    assert_passes("tests/data/sample.vcf vcf.header.info.dp.present eq false");
}

#[test]
fn format_present_for_declared_id() {
    assert_passes("tests/data/sample.vcf.gz vcf.header.format.AD.present eq true");
}

#[test]
fn format_present_does_not_see_info_ids() {
    assert_passes("tests/data/sample.vcf vcf.header.format.DP.present eq false");
}

#[test]
fn samples_count_counts_sample_columns() {
    assert_passes("tests/data/sample.vcf.gz vcf.header.samples.count eq 2");
}

#[test]
fn samples_count_on_sites_only_vcf_is_zero() {
    assert_passes("tests/data/sites_only.vcf vcf.header.samples.count eq 0");
}

#[test]
fn header_metrics_ignore_broken_records() {
    assert_passes("tests/data/truncated.vcf.gz vcf.header.samples.count eq 2");
    assert_passes("tests/data/malformed_record.vcf vcf.header.info.AF.present eq true");
}

#[test]
fn header_metrics_error_on_non_vcf() {
    assert_errors_with(
        "tests/data/example.tsv vcf.header.samples.count eq 1",
        "ERROR. tests/data/example.tsv: invalid VCF header: empty input",
    );
}

#[test]
fn present_guard_skips_when_undeclared() {
    let output = exec(&[
        "assert",
        "tests/data/sample.vcf vcf.records.count gt 100 if tests/data/sample.vcf vcf.header.info.CSQ.present eq true",
    ]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
    assert!(
        stdout(&output).contains("SKIP."),
        "stdout: {}",
        stdout(&output)
    );
}

#[test]
fn run_all_passing_vcf_assertions() {
    let output = exec(&["run", "tests/data/vcf_assertions.txt"]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
    assert_snapshot!("run_vcf_passing_stdout", stdout(&output));
}

#[test]
fn info_number_of_a_flag_is_zero() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.DB.number eq 0");
}

#[test]
fn info_number_unknown_is_a_dot() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.CSQ.number eq '.'");
}

#[test]
fn format_number_per_allele_is_r() {
    assert_passes("tests/data/definitions.vcf vcf.header.format.AD.number eq R");
}

#[test]
fn definition_field_errors_on_undeclared_id() {
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.info.AF.number eq A",
        "ERROR. tests/data/definitions.vcf: INFO AF is not declared",
    );
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.format.DB.number eq 0",
        "ERROR. tests/data/definitions.vcf: FORMAT DB is not declared",
    );
}

#[test]
fn definition_field_rejects_ordering_comparators() {
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.info.DB.number gt 0",
        "unsupported comparator",
    );
}

#[test]
fn info_type_of_a_flag() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.DB.type eq Flag");
    assert_passes("tests/data/definitions.vcf vcf.header.info.DB.type eq \"Flag\"");
}

#[test]
fn info_type_reports_a_non_standard_declaration() {
    let output = exec(&[
        "assert",
        "tests/data/definitions.vcf vcf.header.info.DP.type eq Integer",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("got String"),
        "stdout: {}",
        stdout(&output)
    );
}

#[test]
fn type_is_case_sensitive() {
    assert_passes("tests/data/definitions.vcf vcf.header.format.AD.type ne integer");
    assert_passes("tests/data/definitions.vcf vcf.header.format.AD.type eq Integer");
}

#[test]
fn info_description_contains() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.DB.description contains 129");
    assert_passes("tests/data/definitions.vcf vcf.header.info.DB.description contains 'build 129'");
    assert_passes(
        "tests/data/definitions.vcf vcf.header.info.DB.description eq 'dbSNP membership, build 129'",
    );
}

#[test]
fn format_description_matches() {
    assert_passes(
        "tests/data/definitions.vcf vcf.header.format.AD.description matches '^Allelic depths'",
    );
}

#[test]
fn present_guard_skips_definition_of_undeclared_id() {
    let output = exec(&[
        "assert",
        "tests/data/definitions.vcf vcf.header.info.AF.number eq A if tests/data/definitions.vcf vcf.header.info.AF.present eq true",
    ]);
    assert!(output.status.success(), "stdout: {}", stdout(&output));
    assert!(
        stdout(&output).contains("SKIP."),
        "stdout: {}",
        stdout(&output)
    );
}

#[test]
fn info_source_as_declared() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.CSQ.source eq VEP");
}

#[test]
fn info_version_as_declared() {
    assert_passes("tests/data/definitions.vcf vcf.header.info.CSQ.version eq 110");
}

#[test]
fn info_source_and_version_error_when_not_declared_on_the_line() {
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.info.DB.source eq dbSNP",
        "ERROR. tests/data/definitions.vcf: INFO DB has no Source",
    );
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.info.DB.version eq 129",
        "ERROR. tests/data/definitions.vcf: INFO DB has no Version",
    );
}

#[test]
fn format_has_no_source_metric() {
    assert_errors_with(
        "tests/data/definitions.vcf vcf.header.format.AD.source eq GATK",
        "ERROR. unknown metric: vcf.header.format.AD.source",
    );
}
