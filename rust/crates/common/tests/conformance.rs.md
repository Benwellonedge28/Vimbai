# tests/conformance.rs and its case files

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The program and its fourteen case files exist, with 176 cases in [test_vectors](../test_vectors/manifest.json). They run with the other tests of this
crate. The expected answers were worked out outside this crate, with another language's exact fractions, dates and digests, or come from the published
SHA-256 results. The random values in `properties` come from a fixed start.

| Rule | Where it is tested |
| --- | --- |
| Every case gives the expected answer, and an operation nobody knows is not a pass | `every_case_passes_and_none_is_missing` |
| A group or case that is missing, there twice, empty or not listed fails the run | the cases of `tests/conformance/cases.rs` |
| A vector file that was changed without its digest in the manifest fails the run | `every_case_passes_and_none_is_missing` |

All five allocation cases below pass. An ambiguous local time is refused because the offset is missing; Common has no time zones, so it cannot know of
two. Only run on 64-bit Linux so far, so "the same on every target" is not shown yet. `benches/numerical.rs`, the shared `benches/timing/mod.rs` and
`examples/exact_money.rs` exist too.

Design only. None of these Rust files exists. They are specified together because the case files have one job and one shape. From
FC-422 to FC-439 in [RECONCILED-REQUIREMENTS.md](../RECONCILED-REQUIREMENTS.md), under the rules in
[PORTABLE-CONFORMANCE.md](../docs/conformance/PORTABLE-CONFORMANCE.md).

## Files

`tests/conformance.rs` is the one test program. It names each case file by path, so Cargo does not build them separately, and fails
if a required group is missing, listed twice or empty. `tests/secret.rs` already exists and stays its own program.

| Case file | Must show |
| --- | --- |
| `tests/allocation/cases.rs` | Parts add back to the total, for positive and negative totals; ties break by recipient id |
| `tests/arithmetic/cases.rs` | 0.1 + 0.2 is exactly 0.3; division by zero is an error |
| `tests/compatibility/cases.rs` | Old bytes are unchanged; an unknown version is refused |
| `tests/concurrency/cases.rs` | Sums split between threads equal the sum in order; a failed update shows nothing partial |
| `tests/conformance/cases.rs` | A missing or repeated case id fails the run |
| `tests/cryptography/cases.rs` | Published SHA-256 results match; a stream that stops early gives no digest |
| `tests/determinism/cases.rs` | Fixed input and version give the same bytes on every target |
| `tests/encoding/cases.rs` | Repeated fields are refused; null, absent and zero differ |
| `tests/identifiers/cases.rs` | The same local id in two namespaces stays different |
| `tests/monetary/cases.rs` | USD plus EUR is refused; 0.0000001 survives |
| `tests/precision/cases.rs` | 1/3 stays a fraction or carries bounds; nothing rounds silently |
| `tests/properties/cases.rs` | Exact addition is associative; allocation conserves. No such claim for rounded values |
| `tests/resource_limits/cases.rs` | A huge exponent under a small budget is refused before expansion |
| `tests/temporal/cases.rs` | Adjoining intervals never count a day twice; an ambiguous local time is refused |

## Allocation cases that must be here first

`Money::allocate` in `src/money.rs` failed these until 2026-12-26. It is fixed, and its own tests cover the first four. The new
`monetary/allocation` must pass all five. Amounts are in the smallest unit:

| Total | Weights | Before the fix | Required |
| --- | --- | --- | --- |
| 2 | 1, 1, 1 | never returned | 1, 1, 0 |
| 5 | 1, 1, 1 | never returned | 2, 2, 1 |
| -1 | 1, 1, 1 | never returned | -1, 0, 0 |
| 20000 | twelve equal | never returned | adds to 20000 |
| 3 | 0, 0 | 3, 3 | 2, 1 under a stated even policy, otherwise an error |

Run them under a time limit. The correct method is in
[SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md](../docs/assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md).

## Rules

- Expected results come from published values or an independent calculation. The code under test never writes its own.
- Data lives in `test_vectors/<group>/vectors.json` and is listed with a digest in `test_vectors/manifest.json`. Numbers are strings.
- A case is Pass, Fail, Unsupported or NotRun. Only Pass counts, and an unsupported required case blocks release.
- No network, clock, locale or random seed that is not fixed in the case.
- `benches/numerical.rs` times precision and size scaling and checks each answer before timing it (FC-409).
- `examples/exact_money.rs` adds 0.1 and 0.2 of one currency and shows that adding another currency is refused (FC-411).

Tests that combine Common with specialist crates do not belong here, because `crates/common` may not depend on them. Each specialist
keeps its own tests, and combined ones go in [rust/tests/conformance](../../../tests/conformance/CONFORMANCE-DESIGN.md).
