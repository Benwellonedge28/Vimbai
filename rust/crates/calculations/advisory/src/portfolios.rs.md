# Portfolio and repricing models

Pinned source: [rust/crates/calculations/advisory/src/portfolios.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/portfolios.rs). Git blob `e6e592f532f631a68beda82e4fb7b395f3fa4a36`.

**Observed at the pin.** Fund view sums rounded holding weights and uses fixed 8 percent return/2 percent tracking; portfolio combines independent weighted volatilities; repricing uses six buckets and fixed duration model assumptions.

**Implementation and preservation contract.** Preserve legacy constants and ignored bucket behavior; not measured market data, investment advice or execution authority.

**Acceptance and floor.** Three equal holdings 99.99 percent total rounded weights; test unknown bucket skipped and RSS of two independent volatility contributions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
