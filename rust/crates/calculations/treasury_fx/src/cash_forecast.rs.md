# Daily and weekly legacy cash forecast

Pinned source: [rust/crates/calculations/treasury_fx/src/cash_forecast.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/cash_forecast.rs). Git blob `036e1b2fafd6e71d4ea501a5270034539a1e8700`.

**Observed at the pin.** forecast_cash_flow includes daily/weekly (weekly day1,8 onward), rounded daily rollup, runway from starting cash over average outflow ignoring inflows.

**Implementation and preservation contract.** Keep recurrence limits and no qualified posted cash or liability calendar.

**Acceptance and floor.** Day1 versus day7/8, monthly excluded, zero burn yields None, rollup equals daily display sum.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
