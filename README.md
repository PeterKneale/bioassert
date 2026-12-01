# BioAssert

A CLI tool for asserting properties of files using a simple declarative syntax. Designed for validating pipeline outputs
in bioinformatics workflows.

## Quick start

Install with Homebrew (see [Installation](#installation) for prebuilt binaries, Docker and cargo):

```bash
brew install PeterKneale/tap/bioassert
```

Write your checks to an assertions file. Each line is `<file> <metric> <comparator> <value>`; blank lines and lines
beginning with `#` are ignored, and whitespace between fields is flexible so you can align columns for readability:

```text
# assertions.txt

# Outputs were created and are non-trivial
output.bam     file.exists   eq   true
output.bam     file.size     gt   1MB
results.vcf    file.empty    eq   false

# The sample sheet has the columns we expect
samples.csv    csv.columns.count   eq   5
samples.csv    csv.lines.count     gte  2

# BAM header provenance is intact
output.bam     bam.header.rg.count   gte  1
output.bam     bam.header.hd.so      eq   coordinate
output.bam     bam.header.pg.1.cl eq 'samtools sort'

# The reference genome has the right number of contigs
ref.fasta      fasta.seq.count   eq   25
```

Run them:

```bash
bioassert run assertions.txt
```

`run` defaults to `assertions.txt` when you give no path, so plain `bioassert run` works too.

Each assertion prints a `PASS.`/`FAIL.` line, and the process exits non-zero if any assertion fails or errors, so it
gates a pipeline step cleanly:

```text
PASS. Expected output.bam file.exists eq true, got true
PASS. Expected output.bam file.size gt 1MB, got 5.00MB
PASS. Expected results.vcf file.empty eq false, got false
PASS. Expected samples.csv csv.columns.count eq 5, got 5
PASS. Expected samples.csv csv.lines.count gte 2, got 101
PASS. Expected output.bam bam.header.rg.count gte 1, got 2
PASS. Expected output.bam bam.header.hd.so eq coordinate, got coordinate
PASS. Expected ref.fasta fasta.seq.count eq 25, got 25
```

The same lines are written to a report file (here `assertions.txt.log`) so they can be captured as a pipeline artifact.
See [Writing assertions](#writing-assertions) for more examples, [Metrics](#metrics) for the full reference, and
[Results and exit codes](#results-and-exit-codes) for how exit codes map to outcomes.

## Installation

### Homebrew (macOS and Linux)

```bash
brew install PeterKneale/tap/bioassert
```

### Prebuilt binaries

Download the archive for your platform from the [releases page](https://github.com/PeterKneale/bioassert/releases),
unpack it, and move the `bioassert` binary onto your `PATH`. Builds are provided for macOS (Apple Silicon and Intel)
and Linux (x86_64 and arm64), each with a matching `.sha256` checksum:

```bash
# Example for macOS Apple Silicon (substitute the current version and your platform)
VERSION=3.1.1
curl -LO "https://github.com/PeterKneale/bioassert/releases/download/v${VERSION}/bioassert-${VERSION}-macos-arm64.tar.gz"
tar xzf "bioassert-${VERSION}-macos-arm64.tar.gz"
mv bioassert /usr/local/bin/   # or any directory on your PATH
```

Asset names follow `bioassert-<version>-<platform>.tar.gz`, where `<platform>` is `macos-arm64`, `macos-x86_64`,
`linux-x86_64` or `linux-arm64`.

### Docker

```bash
docker pull ghcr.io/peterkneale/bioassert:latest
```

The `latest` tag always points to the newest release. Every release is also published under its version tag (for example `ghcr.io/peterkneale/bioassert:5.0.0`); pin to one in a pipeline for reproducible runs.

Mount your working directory to `/data` and use that path prefix in your assertions. To run an assertions file:

```bash
docker run --rm -v "$PWD":/data ghcr.io/peterkneale/bioassert run /data/assertions.txt
```

A single assertion can also be passed inline (see the `assert` subcommand below):

```bash
docker run --rm -v "$PWD":/data ghcr.io/peterkneale/bioassert assert "/data/output.bam file.exists eq true"
```

### cargo

If you have a Rust toolchain, install from [crates.io](https://crates.io/crates/bioassert):

```bash
cargo install bioassert
```

## Command-line interface

```
bioassert [OPTIONS] <COMMAND>
```

### Commands

| Command           | Description                                                                  |
|-------------------|------------------------------------------------------------------------------|
| `run [file]`      | Evaluate every assertion in a file (defaults to `assertions.txt`). Blank lines and `#` comments are skipped. |
| `assert "<...>"`  | Evaluate a single assertion passed as one quoted string.                     |
| `suggest <file>`  | Inspect a file and write a starting set of suggested assertions to `<file>.assertions.txt` for you to review. |

`run` is the primary workflow: keep your checks in a version-controlled assertions file and run them as a pipeline step.
`assert` is handy for one-off checks and quick experimentation at the shell. `suggest` bootstraps an assertions file
for a new output, so you start from sensible defaults instead of a blank page (see
[Suggesting a starting set](#suggesting-a-starting-set)).

### Options

| Option                    | Default | Description                                                                                  |
|---------------------------|---------|----------------------------------------------------------------------------------------------|
| `--report-file <FILE>`    | derived | Write the assertion report to `FILE` instead of the default location (see Output below).      |
| `--color <WHEN>`          | `auto`  | When to use ANSI color in console output: `auto`, `always` or `never` (see Color below). Also spelled `--colour`. |
| `--icons <WHEN>`          | `auto`  | When to prefix `PASS`/`FAIL`/`ERROR` console lines with a status icon: `auto`, `always` or `never` (see Icons below). |
| `-h`, `--help`            |         | Print help.                                                                                  |
| `-v`, `--version`         |         | Print the version.                                                                           |

`--report-file`, `--color` and `--icons` are global, so they may appear either before or after the subcommand. For example, `bioassert run checks.txt --color=never` and `bioassert --color=never run checks.txt` are equivalent.

### Results and exit codes

Result lines are written to **stdout**, one per assertion: `PASS.` when the assertion holds and `FAIL.` when it does not. A guarded assertion whose condition is not met is reported as `SKIP.`, a neutral outcome. Errors (invalid syntax, an unknown metric, an unreadable file) are written to **stderr** as `ERROR.` lines. The process exit code reflects the worst outcome across all assertions:

| Exit code | Meaning                                              |
|-----------|------------------------------------------------------|
| `0`       | Every assertion passed.                              |
| `1`       | At least one assertion failed (but none errored).    |
| `2`       | At least one assertion could not be evaluated.       |

A `SKIP` is neutral and never changes the exit code, so a run whose results are only `PASS` and `SKIP` still exits `0`. This makes `bioassert` easy to gate a pipeline step on: a non-zero exit halts the workflow.

### Output

Alongside the console output, `bioassert` writes an **assertion report**: a file built from the results of every executed assertion. It is plain text, one `PASS.`/`FAIL.`/`ERROR.` line per assertion, with no level or module prefixes, no timestamps, no ANSI color and no icons, so it stays easy to read and `grep`. Its location is resolved as follows:

1. `--report-file <FILE>` if given.
2. Otherwise for `run <file>`, the derived path `<file>.log` (for example `checks.txt` reports to `checks.txt.log`).
3. Otherwise `assertions.log` in the current directory.

For example, the report for a failing run reads:

```text
PASS. Expected output.bam file.exists eq true, got true
FAIL. Expected results.vcf file.lines gt 999, got 0
```

### Color

`--color` controls ANSI color on the console only. The leading `PASS` keyword is colored green, and `FAIL`/`ERROR` are colored red. The assertion report file is never colored, regardless of this setting. The flag is also accepted spelled `--colour`.

| Value    | Behaviour                                                                                  |
|----------|--------------------------------------------------------------------------------------------|
| `auto`   | Color only when stdout is a terminal and the `NO_COLOR` environment variable is unset. This is the default, so output stays plain when piped or redirected. |
| `always` | Always color, even when piped. Overrides `NO_COLOR`.                                        |
| `never`  | Never color.                                                                               |

`auto` follows the [`NO_COLOR`](https://no-color.org) convention: setting `NO_COLOR` to any non-empty value disables color. An explicit `--color=always` takes priority over it.

### Icons

`--icons` prefixes each console result line with a status icon: 🟢 for `PASS`, 🔴 for `FAIL` and 🔥 for `ERROR`. It takes the same `auto`/`always`/`never` values as `--color` and follows the same resolution logic, but controls the icons rather than the color:

| Value    | Behaviour                                                                                  |
|----------|--------------------------------------------------------------------------------------------|
| `auto`   | Icons only when stdout is a terminal and `NO_COLOR` is unset. This is the default, so output stays plain when piped or redirected. |
| `always` | Always show icons, even when piped. Overrides `NO_COLOR`.                                   |
| `never`  | Never show icons.                                                                          |

Color and icons are resolved independently, so either can be on while the other is off. The assertion report file is never iconified, so it stays easy to `grep`.

## Writing assertions

An assertions file has one assertion per line:

```
<resource> <metric> <comparator> <value>
```

The first token is a resource locator: a file path for the `file.*`, `csv.*`/`tsv.*`/`psv.*`, `bam.*`, `fasta.*`,
`fastq.*` and `vcf.*` metrics, or an inline literal string for the `text.*` family.

Lines beginning with `#` are comments and blank lines are ignored. A `#` later on a line starts an inline comment
(everything after it is ignored), which is how `suggest` annotates its output; quote a value that must contain a
literal `#`. Whitespace between fields is flexible, so columns can be aligned for readability. Pass the file to
`bioassert run`.

Bare values must be alphanumeric. Values that contain dots, dashes, colons, or spaces (read-group IDs, version strings,
sequence names, descriptions) must be single- or double-quoted: `'H0164.2'`, `'1.6'`, `'Solexa-272222'`,
`'NC_000001.11'`, `'Homo sapiens chromosome 1'`.

### File checks

```text
output.bam     file.exists       eq   true     # file exists
results.vcf    file.empty        eq   false    # not empty
output.bam     file.size         gte  1MB      # at least 1 MB
results.tsv    file.lines        eq   1000     # exactly 1000 lines
results.tsv    file.lines        gte  1        # at least one line
out.log        file.contents     contains       completed     # the log records completion
out.log        file.contents     not contains   'Exception'   # the log has no Exception (replaces grep -v)
reads.bam      file.compression  eq   bgzf     # block-gzip (samtools/tabix); also gzip, bzip2, xz, zstd, zip, none
reads.fastq.gz file.compressed   eq   true     # compressed in some format
```

### CSV / TSV / PSV checks

Replace `csv` with `tsv` (tab-separated) or `psv` (pipe-separated) for those formats. Lines and columns are 1-indexed.

```text
samples.csv   csv.columns.count       eq   3                  # 3 columns
counts.tsv    tsv.lines.count         gt   10                 # more than 10 lines
report.psv    psv.line.2.column.1     eq   Alice              # cell value
samples.csv   csv.line.2.column.3     starts  New             # cell prefix
results.tsv   tsv.line.2.column.2     matches '^[0-9]+$'      # cell regex
junctions.tsv tsv.column.6.data.all   matches '^[+-]$'        # every data row in column 6
junctions.tsv tsv.column.4.all        matches '^JUNC[0-9]+$'  # every row, header included
```

`column.N.all` applies the comparison to every cell in column N (1-indexed) and passes only when they all hold;
`column.N.data.all` does the same but skips the header (line 1), which is what you usually want for a file with a
header row. A header-only or empty file passes vacuously. On failure the report names the first offending row and its
value (e.g. `got line 3 = "NDA"`). Any string comparator works, not just `matches`.

### BAM header checks

Assertions on a BAM file's SAM header live under `bam.header.*`. Read groups (`@RG`) and programs (`@PG`) are
addressed by 0-based index. Values containing dots, dashes, colons or spaces (read-group IDs, library names,
version strings, program command lines) must be quoted.

```text
output.bam   bam.header.rg.count        gte  1                  # at least one read group
output.bam   bam.header.rg.0.sm         eq   NA12878            # sample name (callers group by this)
output.bam   bam.header.rg.0.pl         eq   ILLUMINA           # sequencing platform
output.bam   bam.header.rg.0.lb         eq   'Solexa-272222'    # library name (quoted: dash)
output.bam   bam.header.rg.1.id         eq   'H0164.2'          # second read-group ID (quoted: dot)
output.bam   bam.header.rg.0.pu.present eq   true               # a platform-unit tag is set
output.bam   bam.header.pg.0.pn         eq   bwa                # first program (e.g. the aligner)
output.bam   bam.header.pg.1.cl         contains 'samtools sort' # a program's command line (quoted: space)
output.bam   bam.header.hd.so           eq   coordinate         # file is coordinate-sorted
output.bam   bam.header.sq.count        eq   1                  # exactly one reference sequence
```

### FASTA checks

Assertions on a FASTA file's records live under `fasta.seq.*`, with `fasta.length` as a whole-file total across all
records. Records are addressed by 0-based index, following file order. Sequence names and descriptions that contain
dots, dashes, colons, or spaces must be quoted.

```text
ref.fasta   fasta.seq.count          eq   25                          # 25 records
ref.fasta   fasta.length             gte  3000000000                  # total bases across all records
ref.fasta   fasta.seq.0.name         eq   chr1                        # first record's name
ref.fasta   fasta.seq.0.length       gte  20000000                    # first record's length
ref.fasta   fasta.seq.0.description  eq   'Homo sapiens chromosome 1' # description (quoted: spaces)
ref.fasta   fasta.seq.0.name         matches '^chr[0-9XYM]+$'         # name matches a regex
ref.fasta   fasta.seq.24.present     eq   true                        # a record exists at this index
```

### FASTQ checks

The `fastq.*` family streams a FASTQ file once, transparently decompressing gzip and bgzf (detected from the magic
bytes, not the file name), and assesses the read set in aggregate. `fastq.valid` reports whether every record is well
formed: four lines, an `@` header with a name, a `+` separator and a quality string exactly as long as the sequence,
with no partial record at the end. A malformed or truncated file reports `false` rather than erroring, so it also works
as a guard; the other `fastq.*` metrics error on such a file, with the reason.

```text
reads_R1.fastq.gz   fastq.valid              eq   true       # every record is well formed
reads_R1.fastq.gz   fastq.read.count         gte  1000000    # at least a million reads
reads_R1.fastq.gz   fastq.read.length.max    lte  151        # nothing longer than the kit
reads_R1.fastq.gz   fastq.read.length.min    gte  20         # after trimming
reads_R1.fastq.gz   fastq.quality.encoding   eq   phred33    # not a legacy phred64 file
reads_R1.fastq.gz   fastq.length             gt   0   if reads_R1.fastq.gz fastq.valid eq true  # skip if unsound
```

### VCF checks

The `vcf.*` family reads a plain or bgzipped VCF (`.vcf.gz` or `.vcf.bgz`) with `noodles-vcf`. The header metrics read
only the header, so they are cheap on a whole-genome file; `vcf.records.count` streams the records once.

```text
calls.vcf.gz       vcf.records.count             gt   0       # the caller found something
annotated.vcf.gz   vcf.header.info.CSQ.present   eq   true    # VEP ran
calls.vcf.gz       vcf.header.format.GT.present  eq   true    # genotypes are declared
cohort.vcf.gz      vcf.header.samples.count      eq   96      # no sample dropped
calls.vcf.gz       vcf.header.info.DB.type       eq   Flag    # declared as a flag
calls.vcf.gz       vcf.header.info.DB.number     eq   0
calls.vcf.gz       vcf.header.info.DB.description contains 'build 129'
calls.vcf.gz       vcf.header.format.AD.number   eq   R       # one value per allele, REF included
annotated.vcf.gz   vcf.header.info.CSQ.source    eq   VEP     # annotated by VEP
annotated.vcf.gz   vcf.header.info.CSQ.version   eq   110     # a pinned VEP release
calls.vcf.gz       vcf.header.contig.chr1.length eq   248956422  # GRCh38, not GRCh37
calls.vcf.gz       vcf.header.contigs.0.id       eq   chr1    # chr-prefixed, chr1 first
```

### Text checks

The `text.*` family treats the first token as an inline literal string rather than a file path, so it does no file I/O
and never errors on a missing file. It is handy for quick checks and as a [guard](#conditional-assertions-guards) input.
Quote the literal if it contains dots, dashes, colons or spaces.

```text
sampleA       text.value    eq      sampleA      # literal equals
sampleA       text.value    starts  sample       # literal prefix
sampleA       text.length   eq      7            # character count (Unicode scalars)
```

### Conditional assertions (guards)

Append `if` or `unless` and a full condition to evaluate an assertion only when that condition holds. The condition has
the same `<resource> <metric> <comparator> <value>` shape as an assertion and may target a different file:

```text
report.tsv  tsv.columns.count    eq   18   if      report.tsv  file.exists  eq  true
reads.bam   bam.header.rg.count  gte  1    unless  reads.bam   file.empty   eq  true
```

- `if` runs the assertion when the condition is satisfied; `unless` runs it when the condition is **not** satisfied.
- When the guard is not satisfied the assertion is reported as **SKIP**, a neutral outcome that does not affect the
  exit code (see [Results and exit codes](#results-and-exit-codes)).
- If the guard itself cannot be evaluated (for example its file is missing) the assertion is reported as **ERROR**.
  `file.exists` is the safe guard because it returns `false` rather than erroring on a missing file.

### Suggesting a starting set

Writing an assertions file from scratch for a new output is tedious when you do not yet know its column count, record
count, or size. `bioassert suggest <file>` inspects the file and writes a starting set of assertions to
`<file>.assertions.txt` (or `--output FILE`), which you then review and tighten:

```bash
bioassert suggest junctions.tsv          # writes junctions.tsv.assertions.txt
bioassert suggest junctions.tsv -o checks.txt
bioassert suggest junctions.tsv --force  # overwrite an existing output
```

The output is ordinary assertion syntax with inline `#` comments, so `bioassert run` reads it back directly:

```text
# Generated by bioassert suggest from junctions.tsv
# These are guesses from the file's current state; review and adjust before use.

# file
junctions.tsv file.exists eq true  # file is present
junctions.tsv file.size gt 0B  # file is not empty

# tsv
junctions.tsv tsv.columns.count eq 12  # expected 12 columns
junctions.tsv tsv.lines.count gte 2  # rows within +/- 50% of 4
junctions.tsv tsv.lines.count lte 6
```

The suggestions are **guesses from the file's current state, not verified expectations**: every file gets
`file.exists` and a non-empty `file.size` check; schema-like counts (delimited columns, FASTA records, BAM `@SQ`) are
pinned with `eq`; and quantities that vary run to run (delimited rows, FASTA total length) get a `gte`/`lte` band of
+/- 50%. The defaults chosen per file type are driven by its extension. `suggest` will not overwrite an existing
output unless you pass `--force`, since that file is meant to be hand-edited.

### A single inline assertion

For a one-off check you can skip the file and pass a single assertion to the `assert` subcommand:

```bash
bioassert assert "output.bam file.size gte 1MB"
```

### Console output with color and icons

On a terminal, `auto` shows both by default. To force them on (for example when piping into a pager that understands ANSI), use `--color=always --icons=always`:

```bash
bioassert --color=always --icons=always run checks.txt
```

Each result line is prefixed with its status icon, and the leading keyword is colored (green `PASS`, red `FAIL`/`ERROR`):

```text
🟢  PASS. Expected output.bam file.exists eq true, got true
🔴  FAIL. Expected results.vcf file.lines gt 999, got 0
🔥  ERROR. unknown metric: file.explode
```

(`PASS`/`FAIL` lines go to stdout and `ERROR` lines to stderr; the icons render here, but the green/red keyword coloring only shows on an ANSI-capable terminal.)

### Nextflow

`bioassert` works well as a validation step in a [Nextflow](https://www.nextflow.io/) pipeline. Write the
assertions to a file, then run them with the `run` subcommand. The `--report-file` flag persists the report
so it can be captured as a process output, and a non-zero exit code (1 for a failed assertion, 2 for an error)
fails the task automatically.

```groovy
process REFERENCE_GENOME_ANNOTATIONS_ASSERTIONS {

    tag "reference_genome_annotations"
    label 'process_medium'
    conda "${moduleDir}/environment.yml"
    // pin to a version tag (e.g. :5.0.0) for reproducible pipeline runs
    container "ghcr.io/peterkneale/bioassert:latest"

    input:
    path(annotation)
    path(annotation_decompressed)

    output:
    path("*.log"), emit: log
    tuple val("${task.process}"), val('bioassert'), eval('bioassert --version | sed "1!d;s/.* //"'), emit: versions_bioassert, topic: versions

    script:
    """
    cat <<EOF > assertions.txt
    ${annotation} file.exists eq true
    ${annotation} file.size gt 10MB
    ${annotation_decompressed} file.exists eq true
    ${annotation_decompressed} file.size gt 50MB
    EOF

    bioassert \\
        --report-file reference_genome_annotations_assertions.log \\
        run assertions.txt
    """
}
```

Notes:

- Assertions reference the staged file paths directly. The unquoted heredoc (`<<EOF`) lets Nextflow interpolate
  `${annotation}` into the real filename, and the grammar accepts dotted names like `genome.gff.gz` unquoted.
- Global flags such as `--report-file` go before the `run` subcommand; the assertions file is its positional argument.

### Claude Code skill

A [Claude Code](https://claude.com/claude-code) skill that helps developers and bioinformaticians write bioassert
assertions and wire them into Nextflow processes ships in this repo under [`skills/bioassert/`](skills/bioassert/). It
covers the assertion syntax, the full metric reference, and copy-paste Nextflow process templates (hard gate, advisory,
nf-core module).

The repo doubles as a Claude Code plugin marketplace, so install the skill with the `claude` CLI:

```bash
claude plugin marketplace add PeterKneale/bioassert
claude plugin install bioassert@peterkneale
```

Update or remove it later:

```bash
claude plugin update bioassert@peterkneale
claude plugin uninstall bioassert@peterkneale
```

Installing the plugin makes the skill available to Claude; it does not install the `bioassert` binary itself (see
[Installation](#installation)). Alternatively, copy the skill directory in by hand — Claude Code also discovers skills
under `.claude/skills/`:

```bash
cp -r skills/bioassert /path/to/your-pipeline/.claude/skills/
```

## Syntax

```
<resource> <metric> <comparator> <value> [if|unless <resource> <metric> <comparator> <value>]
```

The first token is a **resource locator**. For file-backed metrics (`file.*`, `csv.*`/`tsv.*`/`psv.*`, `bam.*`,
`fasta.*`, `fastq.*`, `vcf.*`) it is a filesystem path; for the `text.*` family it is an inline literal string. The optional `if`/`unless`
clause is a [guard](#conditional-assertions-guards).

## Metrics

At a glance, every metric grouped by resource family. Each family is detailed, with comparators and value types,
in the sections below.

| Family    | Metric                            | Description                                                       |
|-----------|-----------------------------------|-------------------------------------------------------------------|
| File      | `file.exists`                     | Whether the file exists                                           |
| File      | `file.empty`                      | Whether the file is zero bytes                                    |
| File      | `file.size`                       | File size in bytes                                                |
| File      | `file.lines`                      | Line count                                                        |
| File      | `file.contents`                   | Whole file body, read as a UTF-8 string                           |
| File      | `file.compression`                | Compression format, detected from leading magic bytes             |
| File      | `file.compressed`                 | Whether the file is compressed in any format                      |
| Delimited | `csv.columns.count`               | Number of columns in the header row                               |
| Delimited | `csv.lines.count`                 | Number of lines in the file                                       |
| Delimited | `csv.line.N.column.M`             | Content of the cell at line N, column M (1-indexed)               |
| Delimited | `csv.column.N.all`                | Holds for every cell in column N, header included                 |
| Delimited | `csv.column.N.data.all`           | Holds for every cell in column N, header skipped                  |
| BAM       | `bam.header.rg.count`             | Number of `@RG` read groups                                       |
| BAM       | `bam.header.sq.count`             | Number of `@SQ` reference sequences                               |
| BAM       | `bam.header.pg.count`             | Number of `@PG` program records                                   |
| BAM       | `bam.header.rg.N.<tag>`           | Tag value of read group N (`id`, `sm`, `lb`, `pl`, `pu`, ...)     |
| BAM       | `bam.header.rg.N.present`         | Whether read group N exists                                       |
| BAM       | `bam.header.rg.N.<tag>.present`   | Whether `<tag>` is set on read group N                            |
| BAM       | `bam.header.pg.N.<tag>`           | Tag value of program N (`id`, `pn`, `pp`, `vn`, `cl`)             |
| BAM       | `bam.header.pg.N.present`         | Whether program N exists                                          |
| BAM       | `bam.header.pg.N.<tag>.present`   | Whether `<tag>` is set on program N                               |
| BAM       | `bam.header.hd.vn`                | `@HD` format version (VN)                                         |
| BAM       | `bam.header.hd.so`                | `@HD` sort order (SO)                                             |
| FASTA     | `fasta.seq.count`                 | Number of sequence records                                        |
| FASTA     | `fasta.length`                    | Total bases summed across all records                             |
| FASTA     | `fasta.seq.N.name`                | Name (ID) of record N                                             |
| FASTA     | `fasta.seq.N.description`         | Description of record N                                           |
| FASTA     | `fasta.seq.N.length`              | Length in bases of record N's sequence                            |
| FASTA     | `fasta.seq.N.present`             | Whether a record exists at index N                                |
| FASTA     | `fasta.seq.N.description.present` | Whether record N has a (non-empty) description                    |
| FASTQ     | `fastq.valid`                     | Whether every record is well-formed four-line FASTQ               |
| FASTQ     | `fastq.read.count`                | Number of records                                                 |
| FASTQ     | `fastq.length`                    | Total bases summed across all records                             |
| FASTQ     | `fastq.read.length.min`           | Length of the shortest read                                       |
| FASTQ     | `fastq.read.length.max`           | Length of the longest read                                        |
| FASTQ     | `fastq.quality.encoding`          | `phred33`, `phred64` or `ambiguous`                               |
| VCF       | `vcf.records.count`               | Number of data records                                            |
| VCF       | `vcf.header.info.ID.present`      | Whether an `##INFO` line declares ID                              |
| VCF       | `vcf.header.format.ID.present`    | Whether a `##FORMAT` line declares ID                             |
| VCF       | `vcf.header.samples.count`        | Number of sample columns on the `#CHROM` line                     |
| VCF       | `vcf.header.info.ID.number`       | Declared `Number` of INFO ID (`0`, `1`, `A`, `R`, `G`, `.`)       |
| VCF       | `vcf.header.info.ID.type`         | Declared `Type` of INFO ID                                        |
| VCF       | `vcf.header.info.ID.description`  | Declared `Description` of INFO ID                                 |
| VCF       | `vcf.header.info.ID.source`       | Declared `Source` of INFO ID                                      |
| VCF       | `vcf.header.info.ID.version`      | Declared `Version` of INFO ID                                     |
| VCF       | `vcf.header.format.ID.number`     | Declared `Number` of FORMAT ID                                    |
| VCF       | `vcf.header.format.ID.type`       | Declared `Type` of FORMAT ID                                      |
| VCF       | `vcf.header.format.ID.description` | Declared `Description` of FORMAT ID                              |
| VCF       | `vcf.header.contigs.count`        | Number of `##contig` lines                                        |
| VCF       | `vcf.header.contigs.length`       | Sum of declared contig lengths                                    |
| VCF       | `vcf.header.contig.ID.present`    | Whether a `##contig` line declares ID                             |
| VCF       | `vcf.header.contig.ID.length`     | Declared length of contig ID                                      |
| VCF       | `vcf.header.contig.ID.md5`        | Declared `md5` of contig ID (also `.url`, `.assembly`)            |
| VCF       | `vcf.header.contigs.N.id`         | ID of the contig at 0-based position N (also `.length`)           |
| Text      | `text.value`                      | The inline literal string itself                                  |
| Text      | `text.length`                     | Character count (Unicode scalars)                                 |

The Delimited metrics are shown with the `csv` prefix; replace it with `tsv` (tab-separated) or `psv`
(pipe-separated) for those formats.

### File metrics

| Metric        | Description                    | Comparators                          | Value   |
|---------------|--------------------------------|--------------------------------------|---------|
| `file.exists`      | Whether the file exists        | `eq`, `ne`                           | boolean |
| `file.empty`       | Whether the file is zero bytes | `eq`, `ne`                           | boolean |
| `file.size`        | File size                      | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | size    |
| `file.lines`       | Line count                     | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `file.contents`    | Whole file body, read as a UTF-8 string | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `file.compression` | Compression format, detected from leading magic bytes (no decompression) | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string: `none`, `gzip`, `bgzf`, `bzip2`, `xz`, `zstd`, `zip` |
| `file.compressed`  | Whether the file is compressed in any format | `eq`, `ne`             | boolean |

`file.contents` reads the body into memory and matches the whole string, so it is for
log-sized and config-sized text rather than multi-gigabyte genomes. The reported `got` is a
bounded byte count, never the content, and a non-UTF-8 (binary) file reports an error. Paired
with the `not` modifier (see [Comparators](#comparators)), `out.log file.contents not contains 'Exception'`
checks that a word appears nowhere in a file, which is the native replacement for a `grep -v` pre-step.

### Delimited file metrics (CSV, TSV, PSV)

| Metric                | Description                                     |
|-----------------------|-------------------------------------------------|
| `csv.columns.count`     | Number of columns in the first (header) row                          |
| `csv.lines.count`       | Number of lines in the file                                          |
| `csv.line.N.column.M`   | Content of cell at line N, column M (1-indexed)                      |
| `csv.column.N.all`      | Holds for every cell in column N, header included (1-indexed)        |
| `csv.column.N.data.all` | Holds for every cell in column N, skipping the header row            |

Replace `csv` with `tsv` (tab-separated) or `psv` (pipe-separated) for those formats. The `column.N.all` /
`column.N.data.all` metrics accept any string comparator (`eq`, `ne`, `starts`, `ends`, `contains`, `matches`) and
pass only when it holds for every checked cell; a header-only or empty file passes vacuously.

### BAM header metrics

Metrics on a BAM file's SAM header, all under the `bam.header.*` namespace. Read groups (`@RG`) and programs
(`@PG`) are addressed by 0-based index `N`, following header order. `<tag>` is a 2-letter SAM tag. The `pg`
segment and its tags are matched case-insensitively (`bam.header.PG.count`, `bam.header.pg.0.CL`), since `@PG`
and its tags are uppercase in the SAM header.

| Metric                          | Description                                            | Comparators                          | Value   |
|---------------------------------|--------------------------------------------------------|--------------------------------------|---------|
| `bam.header.rg.count`           | Number of `@RG` read groups                            | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `bam.header.sq.count`           | Number of `@SQ` reference sequences                    | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `bam.header.pg.count`           | Number of `@PG` program records                        | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `bam.header.rg.N.<tag>`         | Tag value of read group N (`id`, `sm`, `lb`, `pl`, `pu`, ...) | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `bam.header.rg.N.present`       | Whether read group N exists                            | `eq`, `ne`                           | boolean |
| `bam.header.rg.N.<tag>.present` | Whether `<tag>` is set on read group N                 | `eq`, `ne`                           | boolean |
| `bam.header.pg.N.<tag>`         | Tag value of program N (`id`, `pn`, `pp`, `vn`, `cl`)  | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `bam.header.pg.N.present`       | Whether program N exists                               | `eq`, `ne`                           | boolean |
| `bam.header.pg.N.<tag>.present` | Whether `<tag>` is set on program N                    | `eq`, `ne`                           | boolean |
| `bam.header.hd.vn`              | `@HD` format version (VN)                              | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `bam.header.hd.so`              | `@HD` sort order (SO), e.g. `coordinate`               | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |

`id` resolves to the record identifier (the `@RG`/`@PG ID` field); other tags resolve to the record's remaining
fields. Reading a tag value (or `@HD` field) that is not set, or a record whose index is out of range, is an
**error**; use the `.present` form to test for presence without erroring. Quote values that contain dots, dashes,
colons or spaces (`'H0164.2'`, `'Solexa-272222'`, `'1.6'`, `'bwa mem ref.fa reads.fq'`).

### FASTA metrics

Metrics on a FASTA file's records, under the `fasta.seq.*` namespace for per-record metrics plus the `fasta.length`
whole-file aggregate. Records are addressed by 0-based index `N`, following file order.

| Metric                            | Description                                                | Comparators                          | Value   |
|-----------------------------------|------------------------------------------------------------|--------------------------------------|---------|
| `fasta.seq.count`                 | Number of sequence records                                 | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `fasta.length`                    | Total bases summed across all records                      | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `fasta.seq.N.name`                | Name (ID) of record N — the first whitespace-delimited header token | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `fasta.seq.N.description`         | Description of record N — header text after the name       | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `fasta.seq.N.length`              | Length in bases of record N's sequence                     | `eq`, `ne`, `lt`, `lte`, `gt`, `gte` | count   |
| `fasta.seq.N.present`             | Whether a record exists at index N                         | `eq`, `ne`                           | boolean |
| `fasta.seq.N.description.present` | Whether record N has a (non-empty) description             | `eq`, `ne`                           | boolean |

`name` is always present for a record; `description` is optional. Reading the name, description, or length of a record
whose index is out of range is an **error**; use the `.present` form to test for presence without erroring. Quote names
and descriptions that contain dots, dashes, colons or spaces (`'NC_000001.11'`, `'Homo sapiens chromosome 1'`).

### FASTQ metrics

Metrics on a FASTQ read set under the `fastq.*` namespace, assessed in aggregate (there are no per-record metrics).
The file is streamed once and never held in memory; gzip and bgzf compression is decompressed transparently. Other
compression formats (bzip2, xz, zstd, zip) are an **error**.

| Metric                   | Description                                                                | Comparators                                         | Value   |
|--------------------------|----------------------------------------------------------------------------|-----------------------------------------------------|---------|
| `fastq.valid`            | Whether every record is well formed and the file ends at a record boundary | `eq`, `ne`                                          | boolean |
| `fastq.read.count`       | Number of records                                                          | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `fastq.length`           | Total bases summed across all records                                      | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `fastq.read.length.min`  | Length of the shortest read (`0` on an empty file)                         | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `fastq.read.length.max`  | Length of the longest read (`0` on an empty file)                          | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `fastq.quality.encoding` | `phred33`, `phred64` or `ambiguous`, inferred from the quality characters  | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |

A record is well formed when it is exactly four lines: an `@` header with a non-empty name, the sequence, a `+`
separator and a quality string the same length as the sequence. Multi-line (wrapped) FASTQ is not accepted. An empty
file is valid with zero records. A file that opens but does not parse reports `fastq.valid` as `false` rather than
erroring, with the reason in brackets on the report line (`got false (record 1 (line 5): unexpected end of file)`);
every other `fastq.*` metric on such a file is an **error** carrying the same reason, so guard them with `fastq.valid`
to skip instead. A missing file is always an **error**.

The encoding is a heuristic: any quality character below `@` proves `phred33`; otherwise any character above `J` is
taken as `phred64`; a file whose characters all lie between, or an empty file, is `ambiguous`.

### VCF metrics

Metrics on a VCF file under the `vcf.*` namespace, parsed with `noodles-vcf`. A `.gz` or `.bgz` file is read as bgzf
(as written by `bgzip` and `bcftools`) and anything else as plain text; plain (non-block) gzip is not supported.

| Metric                               | Description                                                        | Comparators                                         | Value   |
|--------------------------------------|--------------------------------------------------------------------|-----------------------------------------------------|---------|
| `vcf.records.count`                  | Number of data records after the header                            | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `vcf.header.info.<ID>.present`       | Whether an `##INFO` line declares `<ID>`                           | `eq`, `ne`                                          | boolean |
| `vcf.header.format.<ID>.present`     | Whether a `##FORMAT` line declares `<ID>`                          | `eq`, `ne`                                          | boolean |
| `vcf.header.samples.count`           | Number of sample columns (`0` when sites-only)                     | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `vcf.header.info.<ID>.number`        | Declared `Number`: `0`, `1`, `A`, `R`, `G` or `.`                  | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.info.<ID>.type`          | Declared `Type`: `Integer`, `Float`, `Flag`, `Character`, `String` | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.info.<ID>.description`   | Declared `Description`                                             | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.info.<ID>.source`        | Declared `Source` (optional)                                       | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.info.<ID>.version`       | Declared `Version` (optional)                                      | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.format.<ID>.number`      | Declared `Number`, also `LA`, `LR`, `LG`, `P`, `M` in VCF 4.4      | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.format.<ID>.type`        | Declared `Type`: `Integer`, `Float`, `Character`, `String`         | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.format.<ID>.description` | Declared `Description`                                             | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.contigs.count`           | Number of `##contig` lines                                         | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `vcf.header.contigs.length`          | Sum of declared contig lengths                                     | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `vcf.header.contig.<ID>.present`     | Whether a `##contig` line declares `<ID>`                          | `eq`, `ne`                                          | boolean |
| `vcf.header.contig.<ID>.length`      | Declared `length`                                                  | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |
| `vcf.header.contig.<ID>.md5`         | Declared `md5`                                                     | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.contig.<ID>.url`         | Declared `URL`                                                     | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.contig.<ID>.assembly`    | Declared `assembly`                                                | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.contigs.<n>.id`          | ID of the contig at 0-based position `<n>`                         | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string  |
| `vcf.header.contigs.<n>.length`      | Declared `length` of the contig at position `<n>`                  | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count   |

IDs are case-sensitive and must be a plain identifier (`DP`, `AF`, `GT`, `CSQ`); IDs with a leading `_`, a dot or
`1000G` cannot be named. An undeclared ID is `false`, never an error, so `.present` works as a guard. A header-only file
has zero records. A file whose header or records do not parse, including a truncated bgzf stream, is an **error**
with the reason (`invalid VCF header: missing fileformat`, `record 3: unexpected EOL`). The header metrics read only the
header, so they still answer when a later part of the record section is broken. A missing file is always an **error**.

The definition fields (`.number`, `.type`, `.description`) are strings exactly as written in the header, so a `Type`
that contradicts the reserved definition is reported as declared. `Number` may be a letter, so `eq 0` and `eq R` both
work and `.` must be quoted (`eq '.'`); ordering comparators are not available. Unlike `.present`, a definition field
on an undeclared ID is an **error** (`INFO AF is not declared`); guard it with `.present` to skip instead. `.source`
and `.version` exist for INFO only, as in the VCF spec, and are an **error** on an INFO line that does not carry them
(`INFO DB has no Source`).

Contigs are addressed by ID with the singular `vcf.header.contig.<ID>.*`, or by 0-based position in header order with
the plural `vcf.header.contigs.<n>.*`, so `contig.1` is the contig named `1` and `contigs.1` is the second contig.
The positional form reaches IDs the grammar cannot name (`vcf.header.contigs.3.id eq 'NC_000001.11'`) and checks
order. Contig `.present` is `false` for an undeclared ID; every other contig field is an **error** on an undeclared
ID, an out-of-range position, or a line without that key (`contig chrM has no length`), and
`vcf.header.contigs.length` is an **error** if any contig has no length. Quote an `md5` that starts with a digit.

### Text metrics

Metrics on an inline literal string under the `text.*` namespace. The first token is the literal itself (not a file
path), so these never touch the filesystem. Quote the literal if it contains dots, dashes, colons or spaces.

| Metric        | Description                       | Comparators                                         | Value  |
|---------------|-----------------------------------|-----------------------------------------------------|--------|
| `text.value`  | The literal string itself         | `eq`, `ne`, `starts`, `ends`, `contains`, `matches` | string |
| `text.length` | Character count (Unicode scalars) | `eq`, `ne`, `lt`, `lte`, `gt`, `gte`                | count  |

### Comparators

| Comparator | Meaning       | Use with      |
|------------|---------------|---------------|
| `eq`       | equal         | any           |
| `ne`       | not equal     | any           |
| `lt`       | less than     | size, count   |
| `lte`      | less or equal | size, count   |
| `gt`       | greater than  | size, count   |
| `gte`      | >=            | size, count   |
| `starts`   | starts with   | string        |
| `ends`     | ends with     | string        |
| `contains` | contains      | string        |
| `matches`  | regex match   | string        |

Any comparator may be prefixed with `not` to negate it (`not contains`, `not matches`, `not starts`,
`not ends`). It is most useful with the four string comparators, which otherwise have no negation:
`out.log file.contents not contains 'Exception'`, `ref.fasta fasta.seq.0.name not starts 'chrUn'`. With a
numeric comparator it is redundant (`not gt` is `lte`). On the whole-column metrics the negation is applied
**per cell**, so `junctions.tsv tsv.column.6.data.all not contains 'N'` means "no data cell contains N" and the
report names the first cell that does.

### Values

| Type    | Examples                         |
|---------|----------------------------------|
| boolean | `true`, `false`                  |
| size    | `5B`, `1KB`, `2MB`, `1GB`        |
| count   | `0`, `10`, `1000`, `5K`, `5M`, `5G` |
| string  | `Alice`, `"New York"`, `'hello'` |

Count values accept optional decimal multiplier suffixes: `K` = 1,000, `M` = 1,000,000,
`G` = 1,000,000,000 (so `5K` is `5000`). These are case-insensitive and distinct from the
binary, 1024-based size suffixes (`KB`, `MB`, `GB`) used by `file.size`.

