# IRR solver compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/irr.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/irr.rs). Git blob `154d25dfb8753977829a244af23a3f8a54b50fad`.

**Observed at the pin.** irr uses Newton with average flow/investment guess, tolerance and delta1e−4 and 100 iterations; irr_bisection and quick_irr JSON separate entrypoints.

**Implementation and preservation contract.** Keep solver identity/guards; convergence does not guarantee unique root or investment advice.

**Acceptance and floor.** 100 then110 gives roughly10 percent; bracket failure, nonconvergence and multiple sign changes independent.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Return certified interval rather than false exact root

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `154d25dfb8753977829a244af23a3f8a54b50fad`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns qualified bounded root search, not decision advice.

**Typed input and preconditions:** Exact same-currency cash flows at numbered intervals, two rational bounds >−1, positive tolerance, bounded iteration policy.

**Required result:** Exact rational NPV evaluates bracket endpoints. Qualified v1 restricts to one initial outflow and nonnegative subsequent flows with at least one positive; NPV strictly decreases, so exact endpoint 0 is root, otherwise bisect opposite signs and return containing bracket when width <= tolerance.

**Failure/no-effect boundary:** Missing sign bracket, unsupported mixed-sign sequence or budget exhaustion returns no certified estimate. Do not relabel Newton diagnostic as qualified.

**Acceptance cases (NotRun):**

- B103-21-A: Flows −100 and +110 bracket .05–.15 has exact midpoint .10 and NPV zero.
- B103-21-B: Flows −100, +230, −132 are out of v1 domain even if compatibility solver supplies a rate.
