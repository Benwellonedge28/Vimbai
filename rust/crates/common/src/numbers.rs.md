# Legacy numeric compatibility helpers

Pinned source: [rust/crates/common/src/numbers.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/numbers.rs). Git blob `527a3822d8574b88cd0b90a815371336839bcd29`.

**Observed at the pin.** round_dp, money and python_float expose shared f64 rounding and textual compatibility behavior.

**Implementation and preservation contract.** Do not substitute these helpers for canonical exact ledger amounts. Preserve shared compatibility results rather than forking rounding in domains.

**Acceptance and floor.** Compare positive/negative ties, binary-float representation and exact Money alternative on a large synthetic decimal.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Legacy float rounding isolation

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `527a3822d8574b88cd0b90a815371336839bcd29`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns existing f64 compatibility helpers; Calculations owns qualified formula policy.

**Typed input and preconditions:** LegacyFloat or ExactDecimal, MethodVersion, Scale, RoundingMode and ResourceBudget.

**Required result:** Keep legacy rounding for legacy views. Under exact qualified policy, use decimal/rational input from source and round once at declared output boundary; trace if input was already quantized.

**Failure/no-effect boundary:** No financial authority consumes round_dp or money(f64) output as proof of exact input. No silently rewriting historical displayed values.

**Acceptance cases (NotRun):**

- B103-06-A: Exact 2.675 at scale 2 HalfEven produces 2.68 from text evidence regardless of host float behavior.
- B103-06-B: A legacy float containing 2.675 remains a compatibility value and cannot be promoted by formatting as text.
