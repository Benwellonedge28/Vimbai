# Interim YTD and effective tax

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [ifrs/src/interim.rs](../../ifrs/src/interim.rs.md), beside the whole interim report, in exact decimals. The addresses are the same.

Pinned source: [rust/crates/calculations/ratios_statements/src/interim_reporting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/interim_reporting.rs). Git blob `e2b5e31f6e2c0b3fbb940aa667da739ae15ec975`.

**Observed at the pin.** Requires year and nonempty periods or numeric flat figures; actual count emitted, not period_number despite comment. Effective tax guard and comparison fallback .25.

**Implementation and preservation contract.** Preserve input priority and fields; invalid periods do not fall back; fallback not current policy or fiscal completeness.

**Acceptance and floor.** Two periods plus period_number99 returns count2 no field99; present empty list rejected; pretax0 and standard.2 yields difference−.2.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Verify period completeness before YTD

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e2b5e31f6e2c0b3fbb940aa667da739ae15ec975`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements owns totals; Accounting supplies expected period set and benchmark evidence.

**Typed input and preconditions:** ExpectedPeriodIds, unique observations, same-currency exact facts, optional rate components and effective benchmark revision.

**Required result:** Require exact period ID set equality and sum exact totals. For rate requested return exact tax/pretax or UndefinedZeroBase. Benchmark variance requires applicable benchmark independent of arithmetic.

**Failure/no-effect boundary:** Duplicate, missing and mismatched periods cannot qualify; no fixed 25% substitute.

**Acceptance cases (NotRun):**

- B103-14-A: Jan and Mar cannot qualify Jan–Mar YTD without Feb; input permutation does not change result for complete months.
- B103-14-B: Pretax 100 tax 20 with no benchmark returns 1/5 and variance NotAvailable.


## Batch 104 readiness rider: Freeze YTD output across source revision changes

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e2b5e31f6e2c0b3fbb940aa667da739ae15ec975`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns fiscal source cuts; Calculations derives and Reporting publishes.

**Typed input and preconditions:** FiscalCalendarRevision, requested interim period, ordered eligible source revisions and original disclosure scope.

**Required result:** Within the pinned contiguous same-year expected set, return qualified YTD bound to exact source cuts; superseding a January input produces a new manifest, not a live update to prior PDF.

**Failure/no-effect boundary:** Previous-year overlap or missing latest authorized period is not an implicit replacement. Keep existing legacy benchmark and rendering clearly distinguished.

**Acceptance cases (NotRun):**

- B104-28-A: In YTD Jan–Feb, previous-year Jan cannot replace missing current-year Jan.
- B104-28-B: Correction to current January after February release generates new proposed report revision; old report bytes and approval remain unchanged.


## Interim reporting compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of interim reporting. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/interim_reporting.rs`, line 16. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Requires year and nonempty periods or numeric flat figures; actual count emitted, not period_number despite comment. Effective tax guard and comparison fallback .25. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Interim reporting compatibility and qualified results
   ↓
Scoped interim reporting compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Two periods plus period_number99 returns count2 no field99; present empty list rejected; pretax0 and standard.2 yields difference−.2. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
