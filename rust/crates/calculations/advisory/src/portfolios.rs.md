# Portfolio and repricing models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `fund-management-analyze`, `investment-portfolio-analyze` and `interest-rate-risk-analyze`.

| Rule | Where it is tested |
| --- | --- |
| A fund has a return only when `fund_return` is sent. It was 8% for every fund | `a_fund_that_did_not_send_its_return_has_none` |
| Alpha is the return above the market, and the information ratio is that over `tracking_error` | `a_fund_is_compared_with_the_market` |
| `correlation` says how far investments move together; 1 when it is not sent | `a_portfolio_is_as_risky_as_its_parts_move_together`, `an_empty_portfolio_has_no_rates` |
| The interest of next year goes by the gaps within a year | `next_years_interest_goes_by_the_gaps_within_a_year` |
| What the company is worth goes by the `duration` of each item; it is null without them | `the_worth_of_the_company_goes_by_the_durations` |
| An item with another time is refused | `an_item_with_another_time_is_refused` |

Pinned source: [rust/crates/calculations/advisory/src/portfolios.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/portfolios.rs). Git blob `e6e592f532f631a68beda82e4fb7b395f3fa4a36`.

**Observed at the pin.** Fund view sums rounded holding weights and uses fixed 8 percent return/2 percent tracking; portfolio combines independent weighted volatilities; repricing uses six buckets and fixed duration model assumptions.

**Implementation and preservation contract.** Preserve legacy constants and ignored bucket behavior; not measured market data, investment advice or execution authority.

**Acceptance and floor.** Three equal holdings 99.99 percent total rounded weights; test unknown bucket skipped and RSS of two independent volatility contributions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Reconciled implementation contract: Portfolios calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn analyze_fund_management only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

For protected measurements require approved coverage and covariance basis; no fixed sample values or ignored buckets can certify exposure completeness. Source observation: Fund return and tracking error are fixed; repricing only recognizes six buckets and uses a fixed duration gap. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Portfolios calculation evidence contract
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

**Proposed; NotRun.** IV07 (NotRun). Shared acceptance source: Portfolio weights sum to 105% or eligible population lacks one bucket Expected: No qualified aggregation; no hardcoded diversification estimate fallback.. At fn analyze_fund_management verify the file-specific rule and preserve the prior result when its inputs are unqualified.
