# Investor metrics and benchmarks

Pinned source: [rust/crates/calculations/ratios_statements/src/investor_metrics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/investor_metrics.rs). Git blob `7edd4b40e7dba4c42ad07faede36e418d2cdac81`.

**Observed at the pin.** DuPont three/five factors, turnover cycle using365 days and post-combination integer cast; CROIC uses exact-number operations and fixed benchmark; EVA/EPS also provided.

**Implementation and preservation contract.** Keep guard and precision per output. Separate synthetic history from observed markets and modeled benchmark from advice.

**Acceptance and floor.** Zero assets turnover0; fractional DSO/DIO/DPO combined then cast; CROIC exactly .12 and above.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Version day-count and comparisons

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7edd4b40e7dba4c42ad07faede36e418d2cdac81`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations evaluates indicators only.

**Typed input and preconditions:** ScopedFinancialFacts, MetricId, DayCountBasis, optional BenchmarkRevision and DisplayScale.

**Required result:** Use declared basis in exact ratios and compare exact ratio before display rounding. Benchmarks need same metric, basis and scope.

**Failure/no-effect boundary:** Reject expired or incompatible benchmark for assessment while keeping independently qualified ratio; nonfinite legacy float cannot enter.

**Acceptance cases (NotRun):**

- B103-15-A: NetCreditSales 3600 and AverageReceivables 100 give 10 days on 360-day basis versus 365/36 on 365.
- B103-15-B: Exact 0.12001 exceeds an applicable strict 0.12 threshold even if both display 12.00%.
