# European pricing model

Pinned source: [rust/crates/calculations/market_risk/src/options.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/options.rs). Git blob `855bef10fe9c56dd3f4c00cdc54f23176bd572d4`.

**Observed at the pin.** price derives model call/put, Greeks, intrinsic/moneyness and vega per percentage point; DTO wrappers preserve response.

**Implementation and preservation contract.** Retain shape and precision, no real market quote or trade instruction.

**Acceptance and floor.** Model call-put parity, strike equality, zero-notional average guard and wrapper output.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
