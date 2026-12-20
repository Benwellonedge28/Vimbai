# Capital and return math

Pinned source: [rust/crates/calculations/capital_valuation/src/capital_returns.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/capital_returns.rs). Git blob `d5d93843ee7974eebc7332d6f4fcbbee648fc9b7`.

**Observed at the pin.** cost_of_capital adds interest and premium; wacc weights equity/after-tax debt; simple and compound guards zero principal and years.

**Implementation and preservation contract.** Keep percent conventions, existing errors and no financing authority.

**Acceptance and floor.** Equity/debt50 each with rates10/6 percent and modeled tax25 percent yields7.25 percent; zero capital fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Qualify WACC without formatted-percent inference

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d5d93843ee7974eebc7332d6f4fcbbee648fc9b7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns method; Finance supplies scoped debt/equity assumptions.

**Typed input and preconditions:** Nonnegative exact Debt and Equity, same currency, debt/equity rate fractions and tax fraction in [0,1], assumptions revision.

**Required result:** WACC exact equals (Debt × DebtRate × (1−TaxRate) + Equity × EquityRate)/(Debt+Equity), return ratio plus display based on policy.

**Failure/no-effect boundary:** Zero total capital is UndefinedZeroBase; do not parse legacy display as exact and do not approve financing.

**Acceptance cases (NotRun):**

- B103-19-A: Debt 40, equity 60, rates .05/.10 and tax .25 give exact .075.
- B103-19-B: Debt 0 and equity 0 gives UndefinedZeroBase; genuine 0 rate with positive capital remains Defined.


## Capital returns legacy behavior and qualified evidence

### Ownership

This file owns the capital returns interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/capital_returns.rs`, line 24. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. cost_of_capital adds interest and premium; wacc weights equity/after-tax debt; simple and compound guards zero principal and years. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Capital returns legacy behavior and qualified evidence
   ↓
Capital returns result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Equity/debt50 each with rates10/6 percent and modeled tax25 percent yields7.25 percent; zero capital fixture. Verify legacy compatibility separately and do not report an effect absent owner evidence.
