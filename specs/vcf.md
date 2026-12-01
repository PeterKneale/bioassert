# Specification: VCF assertions

## Context

Variant callers, filters and annotators all emit VCF, usually bgzipped. The first question asked of one is how
many variants it holds: a caller that silently produced a header-only file, or a filter that dropped everything, is
the commonest failure. `file.lines` cannot answer this, since it counts header lines too and cannot read a
compressed file. The next questions are about the header contract a downstream step relies on: that the INFO and
FORMAT fields it reads are declared, and that the file carries the expected number of samples (a joint-called
cohort that lost a sample, or a single-sample step handed a multi-sample file). Beyond presence, a downstream parser
depends on each field's definition: a `Flag` read as an `Integer`, or a per-allele `A` field declared with a fixed
count, breaks it as surely as a missing field. An annotation's `Source` and `Version` record which tool and release
produced it. The `##contig` lines record the reference the calls were made against: a file called on the wrong build
(GRCh37 `chr1` is 249,250,621 bases, GRCh38 `chr1` 248,956,422), with `chr`-less names where `chr` names are
expected, or with contigs missing or reordered, breaks a merge, a liftover or an annotation step downstream.

This feature adds these metrics over a plain or bgzipped VCF:

- `vcf.records.count`, the number of data records
- `vcf.header.info.<ID>.present`, whether an `##INFO` line declares `<ID>`
- `vcf.header.format.<ID>.present`, whether a `##FORMAT` line declares `<ID>`
- `vcf.header.samples.count`, the number of sample columns on the `#CHROM` line
- `vcf.header.{info,format}.<ID>.number`, `.type` and `.description`, the declared `Number`, `Type` and
  `Description` of a field
- `vcf.header.info.<ID>.source` and `.version`, the optional `Source` and `Version` of an INFO field
- `vcf.header.contigs.count` and `vcf.header.contigs.length`, the number of `##contig` lines and their summed length
- `vcf.header.contig.<ID>.present`, `.length`, `.md5`, `.url` and `.assembly`, a contig addressed by ID
- `vcf.header.contigs.<n>.id` and `.length`, a contig addressed by its 0-based position in the header

## Constraints and key facts

- **No grammar change.** All are ordinary dot-separated metrics.
- **Parsing is `noodles-vcf`** (`noodles` meta-crate, `vcf` feature, `noodles-vcf` 0.88). `Reader::read_header`
  parses and validates the header into a `vcf::Header`; `Reader::read_record` then reads one record per call and
  returns `0` at end of input. Records are split into their eight fixed columns but not otherwise decoded, so
  counting is cheap.
- **The header metrics are lookups on `vcf::Header`.** `header.infos()` and `header.formats()` are `IndexMap`s keyed
  by ID, and `header.sample_names()` is an `IndexSet` of the `#CHROM` sample columns. Each map value exposes
  `number()`, `ty()` and `description()`. Any other key on the line, including INFO's `Source` and `Version`, is in
  `other_fields()`, an `IndexMap` whose key borrows as `&str`, so it is looked up with `get("Source")`.
- **Contigs are a third map.** `header.contigs()` is an `IndexMap` keyed by contig ID in header order. Each value
  exposes `length()` (`Option<usize>`), `md5()` and `url()` (`Option<&str>`); any other key, including `assembly`,
  is in `other_fields()`.
- **`Number` has no text form in noodles.** `info::Number` and `format::Number` are enums (`Count(n)`,
  `AlternateBases`, `ReferenceAlternateBases`, `Samples`, `Unknown`, and for FORMAT also `LocalAlternateBases`,
  `LocalReferenceAlternateBases`, `LocalSamples`, `Ploidy`, `BaseModifications`) with no `Display`. They are
  rendered back to their header token (`n`, `A`, `R`, `G`, `.`, `LA`, `LR`, `LG`, `P`, `M`), the mapping noodles' own
  writer uses. `Type` implements `Display` and renders as declared.
- **Compression is noodles' too.** The file is opened with `vcf::io::reader::Builder::default().build_from_path`,
  which reads a `.gz` or `.bgz` file as bgzf and anything else as plain text. Compression is decided by the
  extension, unlike fastq's content sniff. Plain (non-block) gzip is not supported; bgzf is what `bcftools`,
  `bgzip` and tabix produce.
- **Only IDs the grammar accepts can be named.** A metric segment must match `[A-Za-z][A-Za-z0-9_]*` or be all
  digits. That covers the reserved and common INFO and FORMAT IDs (`DP`, `AF`, `GT`, `AD`, `CSQ`, `ANN`, `END`,
  `SVTYPE`) and the usual contig names (`chr1`, `chrX`, `chrM`, `1`, `chr1_KI270706v1_random`). The VCF spec also
  allows a leading `_`, dots inside an INFO or FORMAT ID and the reserved `1000G`; those IDs cannot be asserted on.
  Contig names with dots (`NC_000001.11`, `KI270728.1`) or other punctuation (`HLA-A*01:01:01:01`) are common, so
  contigs can also be addressed by position (`vcf.header.contigs.<n>.*`), and the ID compared as a quoted value.

## Behaviour of `noodles-vcf` 0.88

Verified against the crate:

| Input                                              | Result                                     |
|----------------------------------------------------|--------------------------------------------|
| plain `.vcf`, or bgzf `.vcf.gz` / `.vcf.bgz`       | count of records                           |
| header then records, with or without final newline | count of records                           |
| CRLF line endings                                  | count of records                           |
| header only                                        | `0`                                        |
| empty file, or a file whose first line is not `#`  | header error `empty input`                 |
| no `##fileformat` line                             | header error `missing fileformat`          |
| no `#CHROM` line                                   | header error `missing header`              |
| a malformed `##` header line                       | header error `invalid record`              |
| a `#` line after `#CHROM`                          | header error `expected EOF`                |
| a blank line among the records                     | record error `unexpected EOL`              |
| a record with fewer than eight columns             | record error `unexpected EOL`              |
| invalid UTF-8 in a record                          | record error `invalid utf-8 sequence...`   |
| plain gzip named `.gz`                             | header error `failed to fill whole buffer` |
| uncompressed file named `.gz`                      | header error `invalid BGZF header`         |
| bgzf file without a `.gz` / `.bgz` extension       | header error `empty input`                 |
| bgzf truncated inside a data block                 | record error `failed to fill whole buffer` |
| bgzf missing only its end-of-file block            | count of records, no error                 |
| missing file                                       | open error                                 |
| sites-only `#CHROM` line, with or without `FORMAT` | `0` samples                                |
| duplicate sample name on the `#CHROM` line         | header error `duplicate sample name: s1`   |
| `#CHROM` then malformed records                    | header parses                              |
| `.infos()` / `.formats()` lookup                   | exact, case-sensitive                      |
| `##INFO=<ID=DB,Number=0,Type=Flag,...>`            | `Count(0)`, `Flag`, description verbatim   |
| `Number=.` / `Number=R`                            | `Unknown` / `ReferenceAlternateBases`      |
| reserved `DP` declared `Type=String`               | header parses; `ty()` is `String`          |
| `Number=LR` in a VCFv4.2 file                      | header error (v4.4-only value)             |
| `Source="VEP",Version="110"` on an INFO line       | `other_fields()` holds `VEP` and `110`     |
| `##contig=<ID=chr1,length=248956422,assembly=...>` | `length()` `Some`, `assembly` in other     |
| `##contig=<ID=chrM>` (no length)                   | `length()` is `None`                       |
| `##contig` IDs `1` and `NC_000001.11`              | parsed, keyed as written                   |
| two `##contig` lines with the same ID              | header error `duplicate contig ID: chr1`   |
| `##contig=<ID=chr1,length=abc>`                    | header error `invalid record`              |
| no `##contig` lines                                | `0` contigs, not an error                  |
| a record on a contig with no `##contig` line       | header parses; `contigs()` unaffected      |

## Design decisions

- **The count is whatever noodles reads.** A record is one call to `read_record` that returns non-zero. Its rules
  for what is a header and what is a record are not restated or relaxed here.
- **A header-only file is valid with zero records.** This is the common "caller found nothing" output, and
  `vcf.records.count gt 0` is the assertion that catches it.
- **Header metrics read only the header.** They stop after `#CHROM`, so they are cheap on a whole-genome file and
  unaffected by malformed records or a truncation past the first records block. noodles peeks the first byte after
  `#CHROM`, so a truncation inside that first block is a header error. A header error is still an ERROR.
- **IDs are case-sensitive.** `vcf.header.info.DP.present` and `vcf.header.info.dp.present` name different fields,
  as in the VCF spec. Unlike the BAM tag metrics, nothing is case-folded.
- **Segments are matched exactly.** The namespace (`vcf`, `header`, `info`, `format`, `samples`) and the field
  (`present`, `number`, `type`, `description`, `source`, `version`) are lowercase. The ID is always the fourth
  segment, so an ID named `type` or `present` is unambiguous.
- **`.present` reports absence as `false`.** An ID that is not declared is `false`, never an error, so the metric
  works as a guard (`if calls.vcf.gz vcf.header.info.CSQ.present eq true`). A file that cannot be opened or whose
  header does not parse is an ERROR, as for `bam.header.rg.<n>.present`.
- **Definition fields are strings, as written in the header.** `.number` is a string because it may be `A`, `R`, `G`
  or `.`, so `eq 0` and `eq R` both work and `.` must be quoted (`'.'`). Ordering comparators (`gt`, `lt`) are not
  available on any definition field, as for every string metric. `.type` is case-sensitive and reports the declared
  type even when it contradicts the reserved definition, which is the mistake this metric exists to catch.
  `.description`, `.source` and `.version` take every string comparator.
- **An undeclared ID is an ERROR for the definition fields** (`INFO DB is not declared`), as for
  `fasta.seq.<n>.name` on a missing record. `.present` remains the way to test existence; guard with it to SKIP
  instead.
- **`Source` and `Version` are INFO only and optional.** The VCF spec defines them for `##INFO` lines alone, so
  `vcf.header.format.<ID>.source` is not a metric. On a declared INFO ID without the key, `.source` and `.version`
  are an ERROR (`INFO DB has no Source`), as for `fasta.seq.<n>.description` on a record without one. The keys are
  matched exactly as the VCF spec spells them (`Source`, `Version`).
- **Contigs by ID and by position.** `vcf.header.contig.<ID>.*` (singular) names a contig by ID and
  `vcf.header.contigs.<n>.*` (plural, beside `.count` and `.length`) by its 0-based position in header order, so
  `vcf.header.contig.1.length` is the contig named `1` and `vcf.header.contigs.1.length` is the second contig.
  The positional form reaches IDs the grammar cannot name (`vcf.header.contigs.0.id eq 'NC_000001.11'`) and checks
  order (`vcf.header.contigs.0.id eq chr1`).
- **Contig `.present` reports absence as `false`**, as for INFO and FORMAT. Every other contig field on an
  undeclared ID or an out-of-range position is an ERROR (`contig chr9 is not declared`, `contig 30 not found`), as
  is `.length`, `.md5`, `.url` or `.assembly` on a line without that key (`contig chrM has no length`).
- **Contig length is an integer.** `.length` takes every numeric comparator and the count units (`gte 248M`), unlike
  the string definition fields. `.id`, `.md5`, `.url` and `.assembly` are strings compared as written. An `md5`
  that starts with a digit must be quoted, as for any value, since the grammar otherwise reads its leading digits
  as a number.
- **`vcf.header.contigs.length` is the sum of declared lengths**, the header's view of the genome size, and is an
  ERROR if any contig has no length, since a partial sum would mislead. A file with no `##contig` lines has a
  `contigs.count` and `contigs.length` of `0`.
- **Keys are matched exactly** as the VCF spec spells them (`length`, `md5`, `URL`, `assembly`); `URL` is read through
  noodles' `url()`.
- **Declared, not used.** `.present` and the definition fields read the header definitions only. An ID used in
  records but never declared is `false`, and one declared but never used is `true`.
- **A sites-only VCF has zero samples.** A `#CHROM` line with no `FORMAT` column gives `vcf.header.samples.count`
  of `0`, not an error.
- **Every read failure is an error, not a FAIL.** An open, header or record error, including a truncated bgzf
  stream, is an ERROR rather than a value over part of the file. The message prefixes the noodles reason with where
  it occurred: `invalid VCF header: missing fileformat` or `record 3: unexpected EOL`, the record index being 0-based.
- **A missing BGZF end-of-file block is not detected.** noodles reads a bgzf file cut on a block boundary
  cleanly, so it would count fewer records without error.
- **noodles' compression messages are terse.** `failed to fill whole buffer` and `empty input` are passed through
  under the location prefix rather than reinterpreted.
- **Two per-path caches.** The parsed `vcf::Header` is cached in a thread-local keyed by path, as
  `bam::functions::read_header` does, so the header metrics in a `run` parse each file once. The record count is
  cached separately as a `VcfScan { records }`, so a `run` streams each file once, and a header-only `run` never
  streams the records.

## Metric format

| Metric                               | Value type | Meaning                                                             |
|--------------------------------------|------------|---------------------------------------------------------------------|
| `vcf.records.count`                  | integer    | number of data records after the header                             |
| `vcf.header.info.<ID>.present`       | bool       | an `##INFO` line declares `<ID>`                                    |
| `vcf.header.format.<ID>.present`     | bool       | a `##FORMAT` line declares `<ID>`                                   |
| `vcf.header.samples.count`           | integer    | number of sample columns on the `#CHROM` line                       |
| `vcf.header.info.<ID>.number`        | string     | declared `Number` (`0`, `1`, `A`, `R`, `G`, `.`)                    |
| `vcf.header.info.<ID>.type`          | string     | declared `Type` (`Integer`, `Float`, `Flag`, `Character`, `String`) |
| `vcf.header.info.<ID>.description`   | string     | declared `Description`                                              |
| `vcf.header.info.<ID>.source`        | string     | declared `Source` (optional)                                        |
| `vcf.header.info.<ID>.version`       | string     | declared `Version` (optional)                                       |
| `vcf.header.format.<ID>.number`      | string     | declared `Number` (also `LA`, `LR`, `LG`, `P`, `M`)                 |
| `vcf.header.format.<ID>.type`        | string     | declared `Type` (`Integer`, `Float`, `Character`, `String`)         |
| `vcf.header.format.<ID>.description` | string     | declared `Description`                                              |
| `vcf.header.contigs.count`           | integer    | number of `##contig` lines                                          |
| `vcf.header.contigs.length`          | integer    | sum of declared contig lengths                                      |
| `vcf.header.contig.<ID>.present`     | bool       | a `##contig` line declares `<ID>`                                   |
| `vcf.header.contig.<ID>.length`      | integer    | declared `length`                                                   |
| `vcf.header.contig.<ID>.md5`         | string     | declared `md5`                                                      |
| `vcf.header.contig.<ID>.url`         | string     | declared `URL`                                                      |
| `vcf.header.contig.<ID>.assembly`    | string     | declared `assembly`                                                 |
| `vcf.header.contigs.<n>.id`          | string     | ID of the contig at position `<n>`                                  |
| `vcf.header.contigs.<n>.length`      | integer    | declared `length` of the contig at position `<n>`                   |

### Examples

```
calls.vcf.gz     vcf.records.count               gt   0                     # caller found something
calls.vcf.gz     vcf.records.count               gte  4000000               # whole-genome scale
filtered.vcf     vcf.records.count               lte  500                   # filter kept a handful
empty.vcf        vcf.records.count               eq   0                     # header-only file, PASS
annotated.vcf.gz vcf.header.info.CSQ.present     eq   true                  # VEP ran
calls.vcf.gz     vcf.header.info.DP.present      eq   true                  # depth is declared
calls.vcf.gz     vcf.header.format.GT.present    eq   true                  # genotypes are declared
calls.vcf.gz     vcf.header.format.PL.present    eq   false                 # likelihoods stripped
cohort.vcf.gz    vcf.header.samples.count        eq   96                    # no sample dropped
sites.vcf.gz     vcf.header.samples.count        eq   0                     # sites-only
calls.vcf.gz     vcf.header.info.DB.number       eq   0                     # a flag carries no value
calls.vcf.gz     vcf.header.info.DB.type         eq   Flag
calls.vcf.gz     vcf.header.info.DB.description  contains  'build 129'
calls.vcf.gz     vcf.header.format.AD.number     eq   R                     # one per allele, REF included
annotated.vcf.gz vcf.header.info.CSQ.number      eq   '.'                   # unbounded
annotated.vcf.gz vcf.header.info.CSQ.source      eq   VEP                   # annotated by VEP
annotated.vcf.gz vcf.header.info.CSQ.version     eq   110                   # a pinned VEP release
calls.vcf.gz     vcf.header.contigs.count        eq   25                    # chr1-22, X, Y, M
calls.vcf.gz     vcf.header.contig.chr1.length   eq   248956422             # GRCh38, not GRCh37
calls.vcf.gz     vcf.header.contig.chr1.assembly eq   GRCh38
calls.vcf.gz     vcf.header.contig.chrM.present  eq   true
calls.vcf.gz     vcf.header.contigs.0.id         eq   chr1                  # chr-prefixed, chr1 first
calls.vcf.gz     vcf.header.contigs.length       gte  3G                    # whole genome declared
ensembl.vcf.gz   vcf.header.contigs.25.id        eq   'KI270728.1'          # dotted ID, by position
calls.vcf.gz     vcf.header.info.CSQ.type        eq   String                # ERROR (INFO CSQ is not declared)
calls.vcf.gz     vcf.header.info.DB.source       eq   dbSNP                 # ERROR (INFO DB has no Source)
calls.vcf.gz     vcf.header.format.AD.source     eq   GATK                  # ERROR (unknown metric)
calls.vcf.gz     vcf.header.info.DB.number       gt   0                     # ERROR (unsupported comparator)
calls.vcf.gz     vcf.header.contig.chr9.length   gt   0                     # ERROR (contig chr9 is not declared)
calls.vcf.gz     vcf.header.contig.chrM.length   gt   0                     # ERROR (contig chrM has no length)
calls.vcf.gz     vcf.records.count  gt  0  if calls.vcf.gz file.exists eq true        # SKIP when absent
missing.vcf.gz   vcf.records.count               gt   0                     # ERROR (file cannot be opened)
calls.vcf.bz2    vcf.records.count               gt   0                     # ERROR (read as plain, invalid header)
sample.tsv       vcf.header.samples.count        eq   1                     # ERROR (invalid VCF header)
```

## Implementation

- `Cargo.toml`: add the `vcf` feature to `noodles`.
- `src/resources/vcf/mod.rs`, `src/resources/vcf/functions.rs`: `functions.rs` is the only place that touches `noodles::vcf`.
    - `read_header(path) -> Result<Rc<vcf::Header>, FileError>`, opening through `build_from_path` and caching per
      path.
    - `scan(path) -> Result<Rc<VcfScan>, FileError>` with `VcfScan { records: u64 }`, cached per path, and a private
      `count<R: BufRead>(reader: &mut vcf::io::Reader<R>) -> Result<VcfScan, String>` that runs `read_header` then
      `read_record` to the end.
    - `info_present(header, id)`, `format_present(header, id)` and `sample_count(header)`.
    - `Section { Info, Format }` with its `label()` (`INFO`, `FORMAT`), and
      `definition(header, section, id) -> Option<Definition>`, where `Definition { number, ty, description, source,
      version }` holds the fields rendered to strings. `source` and `version` are `Option`, always `None` for FORMAT.
      The private `info_number` / `format_number` map noodles' `Number` enums to header tokens.
    - `format_ids(header)`, the declared FORMAT IDs in header order, for the suggest provider.
    - `contig_count(header)`, `contigs_length(header) -> Result<u64, String>` (the error names the first contig
      without a length), `contig_present(header, id)`, and `contig(header, ContigRef::Id(id) | ContigRef::Index(n))
      -> Option<ContigDef>` where `ContigDef { id, length, md5, url, assembly }` holds `id` and the optional fields.
- `src/resources/vcf/count/executor.rs`: `VcfCountExecutor`, matching exactly `vcf.records.count` and comparing an integer.
- `src/resources/vcf/header/executor.rs`:
    - `VcfHeaderPresentExecutor`, matching `vcf.header.{info,format}.<ID>.present` and comparing a boolean.
    - `VcfHeaderSampleCountExecutor`, matching exactly `vcf.header.samples.count` and comparing an integer.
    - `VcfHeaderFieldExecutor`, matching `vcf.header.{info,format}.<ID>.{number,type,description}` and
      `vcf.header.info.<ID>.{source,version}`, and comparing a string through `Comparator::compare_string`.
- `src/resources/vcf/contig/executor.rs`:
    - `VcfContigsExecutor`, matching exactly `vcf.header.contigs.count` and `vcf.header.contigs.length`, comparing
      an integer.
    - `VcfContigPresentExecutor`, matching `vcf.header.contig.<ID>.present`, comparing a boolean.
    - `VcfContigFieldExecutor`, matching `vcf.header.contig.<ID>.{length,md5,url,assembly}` and
      `vcf.header.contigs.<n>.{id,length}`, comparing `length` as an integer and the rest as strings.
- `src/lib.rs`: `pub mod vcf;`.
- `src/engine/executor.rs`: dispatch lines after the fastq executors.
- `src/resources/vcf/suggest.rs`: `VcfProvider`, registered last in `providers()`. Handles `.vcf`, `.vcf.gz` and
  `.vcf.bgz` by name (as the fastq provider does). It emits, in order, `vcf.header.samples.count eq <n>`, a
  `vcf.header.format.<ID>.present eq true` for each declared FORMAT ID the grammar can name, and a +/- 50% band on
  `vcf.records.count` through `band`, then `vcf.header.contigs.count eq <n>` and, when every contig has a length,
  `vcf.header.contigs.length eq <sum>`, both pinned since the reference is a schema. INFO IDs, the definition fields
  and per-contig lines are not suggested: an annotated file
  declares dozens of INFO IDs, and a definition check is one the author adds deliberately. A header-only file gets
  `gte 0` and `lte 0` on the count, pinning it empty, which matches its current state.
- `CLAUDE.md` and `README.md`: the `vcf` family in the architecture list, the resource-type list and the metric
  reference.

## Testing

Tests sit at one seam, the CLI: they run the compiled binary against fixtures, so they cover dispatch, messages and
exit codes together.

- `tests/resources/vcf/mod.rs`, through `assert`:
    - records: plain and bgzf counts, a header-only file, and the error message for a malformed record, a non-VCF, a
      truncated bgzf, plain gzip and a missing file
    - presence: declared, undeclared and case-mismatched INFO IDs, FORMAT IDs, and that an INFO ID is not a FORMAT ID
    - samples: a two-sample and a sites-only file
    - definitions: `number`, `type` and `description` for INFO and FORMAT, the `.` and `R` numbers, a declared
      non-standard type, case-sensitive types, an undeclared ID and an ordering comparator as errors
    - INFO `source` and `version`, a declared ID without them as an error, and `.source` on FORMAT as an unknown
      metric
    - contigs: count and summed length, a contig by ID and by position (`id`, `length`), `md5`, `url` and `assembly`,
      a numeric comparator with a count unit on `length`, the digit ID `1` versus position `1`, a dotted ID reached by
      position, and as errors an undeclared ID, an out-of-range position, a contig without a length, and the summed
      length when one contig has none
    - header metrics on files with broken records, and `.present` guards that skip
- Through `run`: `tests/resources/vcf/data/vcf_assertions.txt`, all passing, snapshotted.
- `tests/suggest/main.rs`: the suggested lines for `sample.vcf.gz`, a snapshot of the whole output, a
  round trip through `run`, and that `contigs.vcf` gets a contig count but no summed length.
- Fixtures in `tests/resources/vcf/data/`:
    - `sample.vcf`: a VCFv4.2 header with two contigs, `DP` and `AF` INFO, `GT` and `AD` FORMAT, two samples and five
      records; `sample.vcf.gz` is its `bgzip` twin
    - `header_only.vcf`, `sites_only.vcf`, and `malformed_record.vcf` (a three-column third record)
    - `definitions.vcf`: a header-only VCF declaring `DB` as in dbSNP, `CSQ` with `Number=.`, `Source="VEP"` and
      `Version="110"`, `DP` with a non-standard `Type=String`, `AD` with `Number=R`, and `GT`
    - `contigs.vcf`: a header-only VCF declaring, in order, `chr1` with `length`, `assembly`, `md5` and `URL`,
      `NC_000001.11`, a contig named `1` (at position 2, so ID and position disagree), and `chrM` with no length
    - `sample.vcf` already declares `chr1` and `chr2` with lengths, for the summed length and the suggest output
    - `truncated.vcf.gz`: the header, the first three records and the last two in separate bgzf blocks, with its
      last 60 bytes removed so the cut falls inside the last records block. The header must not share a block with
      the cut: noodles' header reader peeks the first byte after `#CHROM`, so a truncation inside the first records
      block breaks the header metrics too.
