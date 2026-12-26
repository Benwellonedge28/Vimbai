# Treasury and covenant estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `cash-pooling-analyze`, `debt-covenants-analyze` and `director-emoluments-analyze`.

| Rule | Where it is tested |
| --- | --- |
| What lies outside the pool above the limit is swept | `what_lies_outside_the_pool_above_the_limit_is_swept` |
| Accounts in two currencies are refused | `two_currencies_are_not_added_up` |
| A condition that is met exactly is met, and warned about | `a_condition_that_is_met_exactly_is_met_and_warned_about` |
| One broken condition is a high risk | `a_broken_condition_is_a_high_risk` |
| Debt with no equity or no earnings behind it breaks the condition | `debt_with_nothing_behind_it_breaks_the_condition` |
| `covenant_limits` are those of the agreement; the usual ones stand in for those not sent | `the_limits_are_those_of_the_agreement` |
| The pay of the directors; `ceo_pay_ratio` compares it with an average employee | `the_pay_of_the_directors_is_added_up` |
| What was not disclosed is named. The check compared the list with itself before | `what_was_not_disclosed_is_named` |

Pinned source: [rust/crates/calculations/advisory/src/treasury.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/treasury.rs). Git blob `4327f792573bbe241e407941d6f99882761a58d9`.

**Observed at the pin.** Cash pooling models only nonpooled excess over threshold; five fixed covenant checks and emolument calculation with itself as disclosure comparator.

**Implementation and preservation contract.** Preserve current signals and constants; no executed sweep, contractual covenant conclusion or audit proof.

**Acceptance and floor.** Test pooled vs nonpooled, 80 percent and three-account boundary, one breach yields HIGH, five emolument components sum.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Reconciled implementation contract: Treasury calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn analyze_cash_pooling only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

Contract-specific effective covenant predicates are explicit inputs; disclosure completeness requires an independent roster and cut; no actual cash sweep. Source observation: Five fixed covenant rules are preserved and emoluments disclosure compares the list to itself. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Treasury calculation evidence contract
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

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct. Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

### Testing

**Proposed; NotRun.** IV09 (NotRun). Shared acceptance source: Exposure stale or risk observation withheld Expected: Possible separately labeled scenario, no verified policy or regulatory clearance.. At fn analyze_cash_pooling verify the file-specific rule and preserve the prior result when its inputs are unqualified.
