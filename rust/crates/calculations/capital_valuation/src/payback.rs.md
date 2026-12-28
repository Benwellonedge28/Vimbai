# Level and variable payback

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to `rust/crates/domains/finance/src/payback_period.rs`, which has the same sums in exact decimals and answers at `/payback-period/*`. No address used this file. B103-22-A and B103-22-B are kept there, and in [appraisal.rs](appraisal.rs.md).

Pinned source: [rust/crates/calculations/capital_valuation/src/payback.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/payback.rs). Git blob `dd3a7bf55196a4600634a31f6c7ae72e1bc42014`.

**Observed at the pin.** payback_period divides by equal positive annual amount or walks unequal cumulative flows with interpolation; unrecovered unequal returns None.

**Implementation and preservation contract.** Retain invalid-positive-flow distinction and compatibility; no settlement facts.

**Acceptance and floor.** 100 flows40,80 gives1.75; equal50 gives2; nonpositive equal and insufficient unequal cases distinct.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Unrecovered is not zero duration

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dd3a7bf55196a4600634a31f6c7ae72e1bc42014`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns payback; Finance supplies flow ordering and interpolation policy.

**Typed input and preconditions:** Positive InitialOutlay, ordered same-currency flows, contiguous periods, interpolation policy v1 piecewise-linear.

**Required result:** Find first closing cumulative inflow >= outlay; if not at boundary, return prior periods plus outstanding/positive crossing-period flow. Return UnrecoveredAtHorizon otherwise.

**Failure/no-effect boundary:** Invalid zero investment or missing observed period is a different state from Unrecovered; no funding effect.

**Acceptance cases (NotRun):**

- B103-22-A: 100 outlay then 40 and 80 yields exact payback 1.75 periods.
- B103-22-B: 100 then flows 30 and 50 is UnrecoveredAtHorizon(2), never zero periods.


## Payback compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of payback. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/payback.rs`, line 17. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. payback_period divides by equal positive annual amount or walks unequal cumulative flows with interpolation; unrecovered unequal returns None. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Payback compatibility and qualified results
   ↓
Scoped payback compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: 100 flows40,80 gives1.75; equal50 gives2; nonpositive equal and insufficient unequal cases distinct. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
