# Static currency service compatibility

Pinned source: [rust/crates/calculations/treasury_fx/src/multi_currency.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/multi_currency.rs). Git blob `ef913957c45776be895e5c7d6c98971601de6d53`.

**Observed at the pin.** convert_fixed uses direct/reciprocal fixed table; process_transaction assumes USD functional behavior and models nonUSD fee; create_hedge uses placeholders.

**Implementation and preservation contract.** Preserve legacy inputs and fields with fixed-table and model labels, no exchange or hedge execution.

**Acceptance and floor.** Known direct and inverse requests, unsupported pair, USD vs nonUSD transaction path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
