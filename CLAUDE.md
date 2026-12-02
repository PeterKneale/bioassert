# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

`bioassert` is a Rust CLI tool for asserting properties of resources using a simple declarative syntax, designed to
validate pipeline outputs in bioinformatics workflows. The primary resource is a file, but the first token of an
assertion is a generic resource locator whose meaning is decided by the metric namespace (`file.*`, `tsv.*`, `bam.*`,
`fasta.*`, `fastq.*`, `vcf.*` treat it as a path; `text.*` treats it as an inline literal). It is a single crate that
builds both a library (`src/lib.rs`) and a binary (`src/main.rs`); only the `bioassert` crate is published.

## Commands

```bash
# Build
cargo build --release          # binary at target/release/bioassert

# Test
cargo test                     # all unit + integration tests
cargo test <test_name>         # single test by name
cargo test --test resources vcf::   # one integration target (resources, cli, engine, suggest), filtered by module

# Run
cargo run -- assert "<file> <metric> <comparator> <value>"
(cd tests/resources && cargo run -- run ../cli/data/assertions.txt)   # fixture paths are relative
cargo run -- suggest tests/resources/delimited/data/junctions.tsv   # writes junctions.tsv.assertions.txt beside it
```

## Architecture

The crate is one package organised into several library modules (under `src/`) plus the binary front end. The modules
were previously separate workspace crates and were merged back into one; their boundaries survive as module boundaries.
Dispatch is driven entirely by the metric (`resources::dispatch` tries each family's `*Executor::try_parse(metric)` in
turn), so the metric's first segment is the resource-type discriminator and the locator is carried along as an opaque
string that the matched executor interprets.

The resource families (items 2 to 8) live under **`src/resources/`**. `resources/mod.rs` holds `FAMILIES`, the family
dispatch order (file, delimited, bam, fasta, fastq, vcf, text), the `dispatch` function the engine calls, and the
`providers()` suggest registry in the same order. Each family folder owns its executors, an `EXECUTORS` table listing
them in dispatch order, a `functions.rs` for the shared work, and (for the file formats) a `suggest.rs` holding its
`SuggestionProvider`.

1. **`src/core/`** — shared types and traits with no dependency on the other modules:
    - `assertion_request.rs` — `AssertionRequest` (raw resource `locator` string, parsed `Comparator`, raw expected
      string); `locator` is interpreted by the matched executor, and `path()` reads it as a filesystem path for the
      file-backed families
    - `comparisons/` — `Comparator` (an `Operator` plus a `negate` flag) and its parsing; `compare` is generic over
      `PartialOrd`. String comparison goes through `Comparator::string_matcher`, which returns a reusable
      `StringMatcher` (compiling any `matches` regex once); `compare_string` is a one-shot convenience wrapper over
      it. Any comparator may be prefixed with `not` (`not contains`, `not matches`, ...); `Comparator::from_str`
      splits the prefix into `negate`, and the negation is applied **per comparison** (XORed inside
      `compare` / `StringMatcher::is_match`, not on the assertion's final result), so a whole-column
      `*.column.N.all not contains 'X'` correctly means "no cell contains X" rather than the De Morgan dual
    - `values/` — `Value` enum (and `BytesValue`); size units are normalised to bytes
    - `executor.rs` — the `AssertionExecutor` trait (`try_parse` + `execute`) and `AssertionExecutionResult`
      (`success`, `actual` and an optional `detail` that the engine appends to the report line in brackets, for
      executors whose actual value alone does not tell the reader why, e.g. `fastq.valid`)
    - `errors.rs` / `file_error.rs` — `BioAssertError` and `FileError`
    - `strings.rs` — `strip_quotes`, applied centrally to the locator in `engine::executor::run_metric` (so a quoted
      path or literal containing spaces resolves) and reused by executors whose expected value may be quoted

2. **`src/resources/file/`** — file-level metric executors, one submodule each (`exists`, `size`, `empty`, `lines`,
   `contents`, `compression`). Each exposes a `File*Executor` that implements `core::AssertionExecutor`, split into
   `executor.rs` (parsing + dispatch) and `functions.rs` (the actual filesystem work). `file.contents` reads the
   whole body as a UTF-8 string and compares it with the string comparators (the file-backed twin of `text.value`);
   it is for log-sized text, reports a bounded byte-count as its actual rather than the body, and errors on a
   non-UTF-8 file. With the `not` modifier, `file.contents not contains 'Exception'` is the native replacement for
   a `grep -v` pre-step. The `compression` submodule hosts two
   executors sharing one detection routine: `file.compression` (a string label, one of `none`, `gzip`, `bgzf`,
   `bzip2`, `xz`, `zstd`, `zip`) and `file.compressed` (a boolean). Detection reads only the leading magic bytes
   (at most 18) and never decompresses, so it is cheap on large genomes; `bgzf` (the block-gzip variant used by
   samtools and tabix) is reported in preference to `gzip` when its `BC` extra-field marker is present, since every
   bgzf file is also a valid gzip file. A common use is a guard, `if reads.gz file.compression eq bgzf`, to gate a
   samtools or tabix step.

3. **`src/resources/delimited/`** — CSV/TSV/PSV metric executors (`column_count`, `line_count`, `cell`, `column_all`),
   same `*Executor` + `functions.rs` shape, with shared helpers in `functions.rs`. `column_all` handles the
   `<prefix>.column.<n>.all` (every line) and `<prefix>.column.<n>.data.all` (skip header) whole-column metrics; it
   streams the file and short-circuits on the first failing row, using `core::comparisons::StringMatcher` so a `matches`
   regex is compiled once rather than per cell.

4. **`src/resources/bam/`** — BAM SAM-header metric executors built on the `noodles` crate, all under the `bam.header.*`
   namespace: `count` (`bam.header.rg.count`, `bam.header.sq.count`, `bam.header.pg.count`), `read_group`
   (`bam.header.rg.<n>.<tag>` and the `.present` variants), `program` (`bam.header.pg.<n>.<tag>` and the `.present`
   variants, for `@PG` records with tags `id`/`pn`/`pp`/`vn`/`cl`), and `header` (`bam.header.hd.vn`,
   `bam.header.hd.so`). The `program` executors match the `pg` segment with `eq_ignore_ascii_case` (so
   `bam.header.PG.count` and `bam.header.pg.0.CL` also parse), and the same count-executor branch is relaxed; SAM tags
   are already case-folded at execute time by `functions::tag_bytes`. `functions.rs` is the only place that touches
   `noodles`; its `read_header` caches the parsed `sam::Header` per path in a thread-local so a `run` over many
   `bam.header.*` assertions parses each file once (note `header.programs()` is a newtype over an `IndexMap`, so
   `program_*` helpers index it through `.as_ref()`). The `bam.header.*` prefix leaves room for future record/body
   metrics under a sibling namespace (e.g. `bam.records.*`).

5. **`src/resources/fasta/`** — FASTA sequence metric executors built on the `noodles` crate, under the `fasta.seq.*`
   namespace for per-record metrics plus the `fasta.length` whole-file aggregate: `count` (`fasta.seq.count`,
   `fasta.length`) and `sequence` (`fasta.seq.<n>.name`, `.description`, `.length`, and the `.present` variants).
   `functions.rs` is the only place that touches `noodles`; its `read_records` scans each file once and caches a
   per-record digest `{ name, description, length }` (never the sequence bytes, so memory stays bounded for
   multi-gigabyte genomes) keyed by path in a thread-local, so a `run` over many `fasta.*` assertions reads each
   file once. The `fasta.seq.*` prefix leaves room for future index metrics (e.g. `fasta.index.*`).

6. **`src/resources/fastq/`** — FASTQ read-set metric executors under the `fastq.*` namespace, assessed in aggregate
   only (per-record `fastq.read.<n>.*` metrics are deliberately not provided): `valid` (`fastq.valid`, a boolean: every
   record is a well-formed four-line record and the file ends on a record boundary), `count` (`fastq.read.count`,
   `fastq.length`), `read_length` (`fastq.read.length.min`, `.max`) and `quality` (`fastq.quality.encoding`, one of
   `phred33`, `phred64`, `ambiguous`, inferred from the quality-character range in a fixed order). `functions.rs` is the
   only place that touches `noodles::fastq` and `flate2`; its `scan` streams the file once, transparently decompressing
   gzip and bgzf (sniffed through `file::compression::functions`, never by extension; other compressions are an error),
   and caches a fixed-size `FastqScan` summary (counts, length and quality bounds, and the reason if invalid) per path
   in a thread-local, never record data, so memory is constant for any read count. `fastq.valid` reports `false` rather
   than erroring on a malformed or truncated file (the `file.exists` pattern) and carries the reason as the result's
   `detail`; the aggregates go through `scan_valid` and are an ERROR with the same reason on such a file, so
   `fastq.valid` is their guard. See `specs/fastq.md`.

7. **`src/resources/vcf/`** — VCF metric executors built on `noodles-vcf`: `count` (`vcf.records.count`) and `header`
   (`vcf.header.{info,format}.<ID>.present`, `vcf.header.samples.count`, and the definition fields
   `vcf.header.{info,format}.<ID>.{number,type,description}` plus INFO-only `vcf.header.info.<ID>.{source,version}`)
   and `contig` (`vcf.header.contigs.{count,length}`, `vcf.header.contig.<ID>.{present,length,md5,url,assembly}`
   by ID, and `vcf.header.contigs.<n>.{id,length}` by 0-based position for IDs the grammar cannot name).
   `functions.rs` is
   the only place that touches `noodles::vcf`. Files are opened with noodles' `Builder::build_from_path`, which picks
   bgzf from a `.gz`/`.bgz` extension (no magic-byte sniff, no plain gzip). `read_header` caches the parsed header per
   path and stops after `#CHROM`; `scan` caches the record count per path. IDs are case-sensitive, an undeclared ID
   is `false`, and any open, header or record error (including truncated bgzf) is an ERROR prefixed with its location
   (`invalid VCF header: ...`, `record N: ...`). The definition fields are strings as declared (`functions::definition`
   renders noodles' `Number` enum back to its header token, since noodles has no `Display` for it), and an undeclared
   ID is an ERROR for them, unlike `.present`; `source`/`version` come from noodles' `other_fields()` and are an
   ERROR when the INFO line lacks them. Note noodles' header reader peeks the first record byte, so a
   truncation inside the first records block breaks the header metrics too. See `specs/vcf.md`.

8. **`src/resources/text/`** — inline text resource executors under the `text.*` namespace: `value` (`text.value`, the
   literal compared as a string) and `length` (`text.length`, its character count compared numerically). The resource is
   the assertion's first token taken verbatim (after central quote-stripping), so there is no I/O and the metrics never
   produce the "could not open" ERROR; they only PASS or FAIL. Same `executor.rs` + `functions.rs` shape as the other
   families. Useful as a guard input, with the caveat that a guard comparing literals known at generation time decides
   little the generator could not.

9. **`src/engine/`** — ties it together:
    - `assertions.pest` — PEG grammar defining the assertion syntax (referenced as
      `#[grammar = "engine/assertions.pest"]`)
    - `parser.rs` — wraps the PEG parser into `Assertion` structs; `parse_assertion` handles a single assertion,
      `parse_file` skips blank lines and full-line `#` comments. The grammar also allows an optional trailing inline
      `# comment` on an assertion (discarded), so an annotated `suggest` output round-trips through `run`; a `#` inside
      a quoted resource or value is not a comment
    - `executor.rs` — `execute_all` / `execute`, which evaluate any guard, run the metric through
      `resources::dispatch` and build an `AssertionReport`
    - `report.rs` — `AssertionReport`, `AssertionResult`, `Outcome`

10. **`src/suggest/`** — the inverse of evaluation: inspects a file and proposes a default set of assertions, written
   to `<file>.assertions.txt` (the same format `run` consumes). `suggestion.rs` (the `Suggestion` line type, its
   `render`, and the `band` helper for the +/- 50% bounds), `provider.rs` (the `SuggestionProvider` trait and the
   `extension` helper) and `orchestrator.rs` (`suggest()` returning a `SuggestResult`, iterating
   `resources::providers()`). Each provider lives in its family as `src/resources/<family>/suggest.rs`, reusing that
   family's property functions. The proposals are heuristic guesses from the file's current state, not
   verified expectations, hence "suggest"; the author reviews and tightens them. See `specs/suggest.md`.

11. **Binary** (`src/main.rs`, `src/cli/`) — `clap` derive API (`src/cli/mod.rs`) with three subcommands, `assert`
   (single string), `run` (path to assertions file), and `suggest` (inspect a file and write suggested assertions).
   `src/cli/report.rs` is the console/file presentation layer; the binary reaches the library modules via the
   `bioassert::` crate path.

## Adding a new metric

1. Add a submodule under the family's folder in `src/resources/` (or a new family folder) with a `*Executor`
   implementing `core::AssertionExecutor` (`executor.rs` for parsing/dispatch, `functions.rs` for the work). A
   file-backed executor reads `request.path()`; a non-file family (like `text`) reads `request.locator` directly.
2. Re-export the new `*Executor` from the family's `mod.rs`.
3. Add it to the family's `EXECUTORS` table in that `mod.rs`; order matters only when two executors could match the same
   metric.
4. Extend `src/engine/assertions.pest` if new metric or value syntax is needed. The `metric` rule already accepts any
   dot-separated chain of identifiers/numbers (e.g. `bam.header.rg.0.sm`), so most new metrics need no grammar change.
5. When adding a whole new resource family, declare it in `src/resources/mod.rs` and add its `EXECUTORS` to `FAMILIES`;
   give it a `suggest.rs` with a `SuggestionProvider` and register that in `providers()` so `suggest` proposes defaults
   for it. Add its integration tests as `tests/resources/<family>/mod.rs` with fixtures in
   `tests/resources/<family>/data/`.

Expected values are matched by the grammar as a bare alphanumeric string, a quoted string, a number (with optional
size/count unit), or a boolean. Values containing dots, dashes, colons, or spaces (e.g. `'H0164.2'`, `'1.6'`,
`'Solexa-272222'`, `'NC_000001.11'`, `'Homo sapiens chromosome 1'`) must be single- or double-quoted; executors
call `core::strip_quotes` to unwrap them.

## Resource types

The first token of an assertion is a resource locator, not necessarily a file path. Its type is decided by the metric
namespace, never by inspecting the locator: `file.*`, `tsv.*`, `bam.*`, `fasta.*`, `fastq.*` and `vcf.*` read the
locator as a path (`request.path()`), while `text.*` reads it verbatim (`request.locator`) as an inline literal. There
is no per-resource prefix on the locator, the metric's first segment already names the type. A mismatched pairing (e.g.
`file.size` on a URL-looking locator) simply errors when the executor tries to open it.

The `text` family supports `text.value` (string comparison against the literal) and `text.length` (its character count,
counted in Unicode scalars). The locator is quoted when it contains dots, dashes, colons or spaces, exactly as for
expected values, and the engine strips those quotes once in `run_metric`. Network resources (`http.*`), structured-data
resources (`json.*`) and a variables layer are designed but not implemented; see `specs/resource-types.md`.

## Conditional assertions (guards)

An assertion may carry an optional guard so it is evaluated only when a condition holds:

```
<resource> <metric> <comparator> <value> if <resource> <metric> <comparator> <value>
<resource> <metric> <comparator> <value> unless <resource> <metric> <comparator> <value>
```

- `if` runs the assertion when the condition is satisfied. `unless` runs it when the condition is not satisfied.
- The condition is syntactically identical to a main assertion: a full
  `<resource> <metric> <comparator> <value>`, with no shorthand. The resource and comparator are always stated, so a
  guard never implies the assertion's own resource or an `eq true`. It may target a different resource
  (`if other.bam bam.header.rg.count gt 0`); to guard a resource on its own existence, name it explicitly
  (`if data.tsv file.exists eq true`). Boolean metrics (`file.exists`, `file.empty`, the `*.present` metrics) are
  the natural fit for `eq true`/`eq false` guards.
- A guard has three outcomes. Satisfied: the assertion runs and reports PASS or FAIL. Not satisfied: the assertion is
  reported as SKIP, a neutral outcome that does not affect the exit code. Cannot be evaluated (for example a
  guard whose file is missing): reported as ERROR. `file.exists` is the safe guard because it returns `false` rather
  than erroring on an absent file.
- The grammar (`src/engine/assertions.pest`) adds an optional `(guard_keyword ~ condition)?` suffix to the `assertion`
  rule, where `condition` is the same `resource ~ metric ~ comparator ~ value` shape as the assertion itself. The
  parser reads the condition positionally, and `src/engine/executor.rs` evaluates the guard (through the same metric
  dispatch as a normal assertion) before the assertion itself. SKIP is an `Outcome` variant in
  `src/engine/report.rs`.
- Boolean composition (`and`, `or`, `not`) is not yet supported. To use `if` or `unless` as a literal expected value,
  quote it. The full design is recorded in `specs/conditional-assertions.md`.

## Suggest command

`bioassert suggest <file>` inspects a file and writes a set of suggested default assertions to
`<file>.assertions.txt` (or `--output FILE`), for the author to review and tighten:

```
bioassert suggest reads.tsv              # writes reads.tsv.assertions.txt
bioassert suggest reads.tsv -o checks.txt
bioassert suggest reads.tsv --force      # overwrite an existing output
```

- The output is ordinary assertion syntax with `#` comments, so `run` consumes it directly (the round-trip is an
  integration test). It opens with a two-line provenance banner, then one `# <prefix>` group per contributing family.
- Each family has a `SuggestionProvider` (`src/resources/<family>/suggest.rs`); `providers()` runs them broadest-first
  (file, delimited, bam, fasta, fastq, vcf), mirroring the executor dispatch order. A provider that does not handle the
  file is skipped; one that handles it but cannot read its properties records a warning (stderr) and is skipped, and the
  rest still contribute.
- Defaults: every file gets `file.exists eq true` and `file.size gt 0B`. Schema-like counts are pinned with `eq`
  (delimited columns, fasta records, bam `@SQ`, vcf samples); quantities that vary run to run get a +/- 50% band of a
  `gte` lower bound and an `lte` upper bound (delimited rows, fasta total length, fastq read count, vcf record count). A
  fastq file also gets `fastq.valid eq true`, its current shortest and longest read as bounds, and its quality encoding
  when not ambiguous. A vcf file also gets `vcf.header.format.<ID>.present eq true` for each declared FORMAT ID the
  grammar can name (INFO IDs are skipped, an annotated file declares dozens), plus `vcf.header.contigs.count eq` and,
  when every contig has a length, `vcf.header.contigs.length eq`. These are guesses from the current file, not verified
  expectations.
- Exit codes: `0` on success, `2` on a fatal error (output exists without `--force`, write fails, or nothing could be
  suggested). Warnings alone keep the exit code `0`. The full design is in `specs/suggest.md`.

## BAM test fixture

`tests/resources/bam/data/sample.bam` is a small header-only BAM regenerated with `cargo run --example gen_sample_bam`.
The SAM header it encodes must stay in sync between `examples/gen_sample_bam.rs`, `src/resources/bam/functions.rs`
(`test_support::SAMPLE_SAM`), and `specs/bam.md`.

## Integration tests

The integration tests run the compiled binary (resolved via `CARGO_BIN_EXE_bioassert`, so a prior `cargo build` is
needed and is handled automatically by `cargo test`). They mirror `src/` as four test targets, each a directory with a
`main.rs`:

- `tests/resources/` — one module per family (`bam/mod.rs`, `vcf/mod.rs`, ...), each with its fixtures in `data/`
  beside it; `delimited/data/` holds the CSV/TSV/PSV fixtures the other targets use.
- `tests/cli/` — the `assert` and `run` subcommands, flags and report output, with the mixed-family assertion files in
  `tests/cli/data/`.
- `tests/engine/` — guards and negated comparators, with their assertion files in `tests/engine/data/`.
- `tests/suggest/` — the `suggest` subcommand, using the family fixtures.

Fixtures live with their family and other targets refer to them there, so a fixture exists once. Tests run the binary
from a fixture directory so paths stay relative: `tests/common/mod.rs` (included by each target) provides
`exec(dir, args)` and `bioassert(dir)`, each family module passes its `DATA` directory and names its own fixtures
bare (`sample.vcf`, other families as `../../file/data/...`), and the `cli`, `engine` and `suggest` targets run from
`FIXTURES` (`tests/resources`), naming fixtures `vcf/data/sample.vcf`. Assertion files use the same relative paths,
so run one from that directory. Console output is verified with `insta` snapshots in a `snapshots/` directory beside
each test source; review changes with `cargo insta review` (or update them with `INSTA_UPDATE=always cargo test`).

## Docker

The Dockerfile uses a two-stage build: a `rust:1.96-slim` builder layer that caches dependency compilation (dummy
`src/main.rs` + `src/lib.rs` trick), then copies the release binary into `debian:bookworm-slim`.
The entrypoint is `bioassert` with no default subcommand.