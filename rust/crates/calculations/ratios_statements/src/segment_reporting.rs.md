# Segment threshold model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [ifrs/src/segments.rs](../../ifrs/src/segments.rs.md), where the same report is kept in one place, in exact decimals. The address is the same.

Pinned source: [rust/crates/calculations/ratios_statements/src/segment_reporting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/segment_reporting.rs). Git blob `52c97c1d03d1c337e80e09a017f84e01eba4219b`.

**Observed at the pin.** report_from_json expects company/year/array; qualifies >=10 percent revenue, abs profit over abs net aggregate, or assets before rounding; fallback IDs and zero absent/null optionals.

**Implementation and preservation contract.** Preserve net denominator and rounding order; no independent proof of segment balances, eliminations or compliance.

**Acceptance and floor.** Exactly10 qualifies vs9.99; offset total net zero no profit criterion; missing ID segment-1, missing required amount error.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Record disclosure decision on exact pre-round basis

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `52c97c1d03d1c337e80e09a017f84e01eba4219b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting supplies approved segment policy; Calculations evaluates; Reporting presents.

**Typed input and preconditions:** SegmentDefinitionRevision, scoped observation sums, common measurement basis, exact threshold comparator and rendering scale.

**Required result:** Assess on exact comparable sums and declared threshold before display rounding. Keep raw fraction and rendered share distinct and pin segment definitions to report cut.

**Failure/no-effect boundary:** Undefined denominator is NotEvaluated. Segment definition or basis mismatch cannot expand qualification or overwrite historic results.

**Acceptance cases (NotRun):**

- B104-29-A: Exact share 0.09996 can display 10.0% but fails a 0.10 inclusive eligibility threshold; exact 0.10 passes.
- B104-29-B: Restated segment definition with unchanged period causes a new report manifest and never changes prior approved bytes.


## Segment reporting compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of segment reporting. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/segment_reporting.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. report_from_json expects company/year/array; qualifies >=10 percent revenue, abs profit over abs net aggregate, or assets before rounding; fallback IDs and zero absent/null optionals. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Segment reporting compatibility and qualified results
   ↓
Scoped segment reporting compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Exactly10 qualifies vs9.99; offset total net zero no profit criterion; missing ID segment-1, missing required amount error. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
