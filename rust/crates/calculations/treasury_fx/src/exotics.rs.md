# Exotic derivative approximations

Pinned source: [rust/crates/calculations/treasury_fx/src/exotics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/exotics.rs). Git blob `7109ad754531ae47b67de61f7e26734daed19a6d`.

**Observed at the pin.** price_derivative approximates Asian by scaled volatility/half tenor, lookback vanilla×1.5, binary via d2, barrier via probability; several Greeks remain vanilla.

**Implementation and preservation contract.** Preserve approximation limits and branch output, not independent pricing evidence or trade authority.

**Acceptance and floor.** Lookback 1.5× vanilla within fixture tolerance, Asian differs with same gamma, barrier below vanilla fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
