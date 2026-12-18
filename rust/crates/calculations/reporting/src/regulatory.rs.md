# Regulatory forms heuristic

Pinned source: [rust/crates/calculations/reporting/src/regulatory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/regulatory.rs). Git blob `a2a520ad78a7f7a1220e0000ee7b48300a5a2fff`.

**Observed at the pin.** generate_report builds filing reference and ValidationCheck outputs; several report types only evaluate completeness, not substantive thresholds.

**Implementation and preservation contract.** Preserve actual response shape and recognize no regulated filing, legal advice, or compliance qualification. Any future validation rules require distinct version and current authoritative basis.

**Acceptance and floor.** Missing required data fails selection; completeness-only FX or capital fixture distinguished from actual regulatory determination and submission.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Do not certify filing from local validation

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a2a520ad78a7f7a1220e0000ee7b48300a5a2fff`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations produces diagnostics only; Regulatory policy owner supplies applicable version; external recipient alone evidences acceptance.

**Typed input and preconditions:** Jurisdiction and regime identifiers, period, RulesetRevision, exact qualified fields, candidate package digest and optional independent receipt.

**Required result:** Return scoped diagnostic outcomes per input and rule. Distinguish Prepared, LocallyValidated and Acknowledged; only link an acknowledgment that matches package identity.

**Failure/no-effect boundary:** Hardcoded legacy thresholds and generated REG reference are not actual current law, current approval, submission or acknowledgment.

**Acceptance cases (NotRun):**

- B104-05-A: A summary generated with nonempty data but no required validation rule pack is NotEvaluated rather than certified.
- B104-05-B: A receipt for digest A never changes the outcome for candidate digest B.
