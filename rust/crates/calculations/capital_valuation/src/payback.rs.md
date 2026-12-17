# Level and variable payback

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
