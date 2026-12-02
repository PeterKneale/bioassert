# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [7.0.0](https://github.com/PeterKneale/bioassert/compare/v6.1.0...v7.0.0) - 2026-12-02

### Other

- group resource families under src/resources and mirror the layout in tests ([#94](https://github.com/PeterKneale/bioassert/pull/94))

## [6.1.0](https://github.com/PeterKneale/bioassert/compare/v6.0.0...v6.1.0) - 2026-12-01

### Added

- add vcf.header contig metrics by ID and by position ([#93](https://github.com/PeterKneale/bioassert/pull/93))

### Other

- build macOS binaries on macos-15 and allow a manual rebuild by tag ([#91](https://github.com/PeterKneale/bioassert/pull/91))

## [6.0.0](https://github.com/PeterKneale/bioassert/compare/v5.1.0...v6.0.0) - 2026-12-01

### Added

- add vcf.* metrics for records and header declarations ([#89](https://github.com/PeterKneale/bioassert/pull/89))
- add fastq aggregate metrics on the same scan
- add fastq.valid with transparent gzip and a reported reason

### Other

- cover all compression labels and a guard error in run fixtures ([#82](https://github.com/PeterKneale/bioassert/pull/82))

## [5.1.0](https://github.com/PeterKneale/bioassert/compare/v5.0.1...v5.1.0) - 2026-07-17

### Added

- add @PG program header inspection and assertions ([#74](https://github.com/PeterKneale/bioassert/pull/74)) ([#77](https://github.com/PeterKneale/bioassert/pull/77))

### Other

- Update README.md ([#80](https://github.com/PeterKneale/bioassert/pull/80))
- Add PG header check for samtools sort in README ([#79](https://github.com/PeterKneale/bioassert/pull/79))
- Add permissions ([#78](https://github.com/PeterKneale/bioassert/pull/78))
- add case insensitive tests ([#75](https://github.com/PeterKneale/bioassert/pull/75))
- add a metrics overview table and exercise every metric in the passing fixture ([#72](https://github.com/PeterKneale/bioassert/pull/72))

## [5.0.1](https://github.com/PeterKneale/bioassert/compare/v5.0.0...v5.0.1) - 2026-06-27

### Other

- track plugin version and sync it from release-plz ([#70](https://github.com/PeterKneale/bioassert/pull/70))

## [5.0.0](https://github.com/PeterKneale/bioassert/compare/v4.1.1...v5.0.0) - 2026-06-26

### Added

- add a not comparator modifier and the file.contents metric ([#68](https://github.com/PeterKneale/bioassert/pull/68))

## [4.1.1](https://github.com/PeterKneale/bioassert/compare/v4.1.0...v4.1.1) - 2026-06-25

### Fixed

- show descriptions for the assert and run subcommands in --help ([#65](https://github.com/PeterKneale/bioassert/pull/65))

## [4.1.0](https://github.com/PeterKneale/bioassert/compare/v4.0.0...v4.1.0) - 2026-06-25

### Added

- tell the user how to run suggested assertions ([#64](https://github.com/PeterKneale/bioassert/pull/64))

## [4.0.0](https://github.com/PeterKneale/bioassert/compare/v3.1.3...v4.0.0) - 2026-06-25

### Added

- add `suggest` command to bootstrap assertions files ([#63](https://github.com/PeterKneale/bioassert/pull/63))

### Fixed

- echo comparators as written in assertion output ([#60](https://github.com/PeterKneale/bioassert/pull/60))
- use lowercase -v for the version flag ([#61](https://github.com/PeterKneale/bioassert/pull/61))

### Other

- specify the bioassert generate command ([#59](https://github.com/PeterKneale/bioassert/pull/59))

## [3.1.3](https://github.com/PeterKneale/bioassert/compare/v3.1.2...v3.1.3) - 2026-06-25

### Other

- use RELEASE_PLZ_TOKEN for the Homebrew formula push ([#58](https://github.com/PeterKneale/bioassert/pull/58))
- auto-update the Homebrew tap formula on each release ([#56](https://github.com/PeterKneale/bioassert/pull/56))

## [3.1.2](https://github.com/PeterKneale/bioassert/compare/v3.1.1...v3.1.2) - 2026-06-25

### Other

- refresh README for consumers and document current features ([#55](https://github.com/PeterKneale/bioassert/pull/55))
- install the Claude Code skill via the claude plugin CLI ([#53](https://github.com/PeterKneale/bioassert/pull/53))

## [3.1.1](https://github.com/PeterKneale/bioassert/compare/v3.1.0...v3.1.1) - 2026-06-24

### Other

- build x86_64 macOS on the macos-14 arm runner ([#51](https://github.com/PeterKneale/bioassert/pull/51))

## [3.1.0](https://github.com/PeterKneale/bioassert/compare/v3.0.1...v3.1.0) - 2026-06-24

### Added

- add bioassert metrics reference and Nextflow patterns documentation

### Other

- friendly platform names and version in release binary filenames ([#50](https://github.com/PeterKneale/bioassert/pull/50))
- add lint and security-audit jobs ([#47](https://github.com/PeterKneale/bioassert/pull/47))

## [3.0.1](https://github.com/PeterKneale/bioassert/compare/v3.0.0...v3.0.1) - 2026-06-24

### Other

- Create LICENSE
- Create CODE_OF_CONDUCT.md
- build and attach platform binaries on release

## [3.0.0](https://github.com/PeterKneale/bioassert/compare/v2.0.0...v3.0.0) - 2026-06-24

### Added

- add file.compression and file.compressed metrics
- generalise the first token to a resource locator and add text resources

### Fixed

- accept K/M/G count-unit suffixes on numeric values

### Other

- cover text.* metrics in exhaustive assertions.txt fixture
- fix stale full_condition refs and drop em dash from parser comment
- [**breaking**] require full form for guard conditions

## [2.0.0](https://github.com/PeterKneale/bioassert/compare/v1.4.0...v2.0.0) - 2026-06-23

### Added

- add conditional assertions (if/unless guards)
- add whole-column delimited assertions (column.N.all, column.N.data.all)
- add FASTA sequence assertions (fasta.seq.*, fasta.length) ([#26](https://github.com/PeterKneale/bioassert/pull/26))

### Other

- make assertions.txt exhaustive across all metrics
- rename file
- improve formatting and clarity in BAM and FASTA documentation
- add FASTA spec test plan (test files and tests)
- lead README with quick start and assertions.txt examples ([#28](https://github.com/PeterKneale/bioassert/pull/28))

## [1.4.0](https://github.com/PeterKneale/bioassert/compare/v1.3.2...v1.4.0) - 2026-06-21

### Added

- default `run` to assertions.txt when no file given ([#24](https://github.com/PeterKneale/bioassert/pull/24))

## [1.3.2](https://github.com/PeterKneale/bioassert/compare/v1.3.1...v1.3.2) - 2026-06-21

### Fixed

- *(docker)* install procps for Nextflow task metrics ([#19](https://github.com/PeterKneale/bioassert/pull/19))

### Other

- add Nextflow process example to README ([#23](https://github.com/PeterKneale/bioassert/pull/23))
- Add BAM header assertions ([#20](https://github.com/PeterKneale/bioassert/pull/20))

## [1.3.1](https://github.com/PeterKneale/bioassert/compare/v1.3.0...v1.3.1) - 2026-06-21

### Other

- use PAT for release-plz so releases trigger docker workflow

## [1.3.0](https://github.com/PeterKneale/bioassert/compare/v1.2.0...v1.3.0) - 2026-06-20

### Added

- make --color, --icons and --report-file global options
- decouple assertion report from application logging
- add version command to CLI

### Other

- merge workspace crates into single bioassert crate

## [1.2.0](https://github.com/PeterKneale/bioassert/compare/bioassert-v1.1.0...bioassert-v1.2.0) - 2026-06-19

### Added

- add version command to CLI
- add version command to CLI

### Other

- release v1.1.0

## [1.1.0](https://github.com/PeterKneale/bioassert/releases/tag/bioassert-v1.1.0) - 2026-06-19

### Other

- update bioassert dependencies to version 1.1.0
- *(bioassert)* release v0.1.0
- Update Cargo.toml files to use workspace settings and add descriptions for bioassert packages
- Update Cargo.toml files to use workspace settings and add descriptions for bioassert packages
- Refactor assertion handling by introducing AssertionRequest struct and updating executors to use it
- Refactor module structure to integrate bioassert dependencies and update assertion parsing logic
- Refactor metric executors to use a unified module structure and rename MetricExecutor to AssertionExecutor
- Refactor metric executors to use a unified module structure and rename MetricExecutor to AssertionExecutor
- Refactor metric executors to use specific error types and streamline execution logic
- Refactor metric execution by introducing Comparator enum and updating executors to use it
- Add metric executors for delimited cell, column count, line count, file existence, and size checks
- Refactor error handling by introducing BioAssertError and FileError types, updating execute functions to use specific error types
- Refactor metric handling by removing unused MetricError and adding utility functions for delimiter parsing
- Add execution logic for assertions with metric handling and result announcement
- Add insta for snapshot testing and update integration tests for output validation
- Refactor exit codes for assertions and improve error handling in main function
- Refactor exit codes for assertions and improve error handling in main function
- Move test data files into tests/data/ subdirectory
- Exit with code 1 when any assertion fails
- Update README to focus on usage, quick start and examples
- Refactor imports and formatting across multiple files for consistency
- Refactor imports and formatting across multiple files for consistency
- Add metric executors for delimited cell, column count, line count, file existence, emptiness, lines, and size
- Add comprehensive tests for comparator and metric parsing functionality
- Add TSV support with new assertions and integration tests
- Add TSV support with new assertions and integration tests
- Add CSV support with new metrics and comparators for assertions
- Add CLAUDE.md for project guidance and architecture overview
- Update Dockerfile to use Rust 1.96 and improve README formatting
- Update Dockerfile to use Rust 1.96 and improve README formatting
- Expose crate as a library alongside the CLI binary
- Add Dockerfile
- add integration test
- add integration test
- Fix lt to lte
- Add initial implementation of bioassert CLI tool with file assertions

## [0.1.0](https://github.com/PeterKneale/bioassert/releases/tag/bioassert-v0.1.0) - 2026-06-18

### Other

- Update Cargo.toml files to use workspace settings and add descriptions for bioassert packages
- Update Cargo.toml files to use workspace settings and add descriptions for bioassert packages
- Refactor assertion handling by introducing AssertionRequest struct and updating executors to use it
- Refactor module structure to integrate bioassert dependencies and update assertion parsing logic
- Refactor metric executors to use a unified module structure and rename MetricExecutor to AssertionExecutor
- Refactor metric executors to use a unified module structure and rename MetricExecutor to AssertionExecutor
- Refactor metric executors to use specific error types and streamline execution logic
- Refactor metric execution by introducing Comparator enum and updating executors to use it
- Add metric executors for delimited cell, column count, line count, file existence, and size checks
- Refactor error handling by introducing BioAssertError and FileError types, updating execute functions to use specific error types
- Refactor metric handling by removing unused MetricError and adding utility functions for delimiter parsing
- Add execution logic for assertions with metric handling and result announcement
- Add insta for snapshot testing and update integration tests for output validation
- Refactor exit codes for assertions and improve error handling in main function
- Refactor exit codes for assertions and improve error handling in main function
- Move test data files into tests/data/ subdirectory
- Exit with code 1 when any assertion fails
- Update README to focus on usage, quick start and examples
- Refactor imports and formatting across multiple files for consistency
- Refactor imports and formatting across multiple files for consistency
- Add metric executors for delimited cell, column count, line count, file existence, emptiness, lines, and size
- Add comprehensive tests for comparator and metric parsing functionality
- Add TSV support with new assertions and integration tests
- Add TSV support with new assertions and integration tests
- Add CSV support with new metrics and comparators for assertions
- Add CLAUDE.md for project guidance and architecture overview
- Update Dockerfile to use Rust 1.96 and improve README formatting
- Update Dockerfile to use Rust 1.96 and improve README formatting
- Expose crate as a library alongside the CLI binary
- Add Dockerfile
- add integration test
- add integration test
- Fix lt to lte
- Add initial implementation of bioassert CLI tool with file assertions
