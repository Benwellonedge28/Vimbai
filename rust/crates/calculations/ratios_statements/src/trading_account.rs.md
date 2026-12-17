# Trading account compatibility

Pinned source: [rust/crates/calculations/ratios_statements/src/trading_account.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/trading_account.rs). Git blob `02ea62d83cd14a1c43d031308f21473440b911f6`.

**Observed at the pin.** generate_trading_account net sales less returns, COGS including opening/purchases/carriage/wages/overhead less closing, gross result and two-place percent with zero guard.

**Implementation and preservation contract.** Preserve raw subtotals and possible negative gross without effect on inventory or ledger.

**Acceptance and floor.** Pinned net480000 COGS340000 gross140000 margin29.17 percent closing45000; zero net sales returns zero percentage.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).
