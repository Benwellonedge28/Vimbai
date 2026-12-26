# IRR solver compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The one place that looks for a rate of return. `/irr` and `vimbai_service_finance` use it.

| Rule | Where it is tested |
| --- | --- |
| A rate that ends is exact (B103-21-A) | `a_rate_that_ends_is_found_exactly` |
| Any other is right to ten places | `a_rate_that_does_not_end_is_right_to_ten_places` |
| Money received first has a rate as well | `money_received_first_has_a_rate_as_well` |
| Flows that turn more than once, or never, have none, and the reason is given (B103-21-B) | `flows_that_turn_twice_have_no_single_rate` |
| The quick answer is a percentage with four places | `the_quick_answer` |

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


## Reconciled implementation contract: Irr calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn npv_at_rate only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

Declare search domain, tolerance and deterministic resource budget; incomplete root search is indeterminate, not a selected rate. Source observation: Newton uses a fixed starting guess/iterations and bracketed fallback is separate. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Irr calculation evidence contract
   ↓
Owning reader evaluating the result at its declared cut
~~~

### Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable. Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct. Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

### Testing

**Proposed; NotRun.** ASR05 (NotRun). Shared acceptance source: Asset USD 600 carrying amount with verified USD 450 recoverable amount Expected: USD 150 impairment calculation only; requires approved accounting treatment and durable posting evidence before qualified carrying balance changes. At fn npv_at_rate verify the file-specific rule and preserve the prior result when its inputs are unqualified.
