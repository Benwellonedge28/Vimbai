# Server admission layer scan

Pinned source: [rust/xtask/src/servers.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/servers.rs). Git blob `d888b052187155cb770b5b48ea0e02eb22c3bd75`.

**Observed at the pin.** servers and servers_missing_the_door find recognized Rust HTTP entrypoints and whether they are wrapped by the expected limits layer.

**Implementation and preservation contract.** Treat lexical layer presence as structural evidence only; it does not prove runtime admission, auth or absence of overload.

**Acceptance and floor.** A supported axum serve call without govern is flagged; wrapped path remains structural, not tested availability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
