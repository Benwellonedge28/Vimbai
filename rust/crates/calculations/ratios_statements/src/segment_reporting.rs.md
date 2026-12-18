# Segment threshold model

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
