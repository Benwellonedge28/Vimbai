# Merger compatibility estimates

Pinned source: [rust/crates/calculations/capital_valuation/src/merger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/merger.rs). Git blob `fa9b217b88cc6006eac5be4487af451f1b3fa4e2`.

**Observed at the pin.** Uses fixed valuation multiples and weights; horizon IRRs scale ratio, accretion compares equity per revenue instead of EPS.

**Implementation and preservation contract.** Retain compatibility and guard labels, not actual valuation, compounded IRR, or execution.

**Acceptance and floor.** Target equity100 premium20 percent yields110/120/90 and weighted110; zero EBITDA/revenue separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Label merger methods for what they calculate

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fa9b217b88cc6006eac5be4487af451f1b3fa4e2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns declared valuation arithmetic; Finance owns valuation evidence acceptance.

**Typed input and preconditions:** Exact Amounts, dated Assumptions, MethodRevision, optional independent DCF and comparable evidence.

**Required result:** Persist output MethodClass Proxy unless supported inputs and declared true-method evidence exist. Exact decimal proxy money remains exact; label assumptions and output basis.

**Failure/no-effect boundary:** A field named DCF or IRR is not proof of those methods. Do not auto-approve any deal or write accounting values.

**Acceptance cases (NotRun):**

- B103-27-A: Exact target-equity proxy 400 × 1.1 returns 440 labelled EquityMultipleProxy.
- B103-27-B: Missing dated cash flow schedule blocks DCF qualification even though legacy 440 exists.
