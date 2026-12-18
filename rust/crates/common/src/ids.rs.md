# Service response identity

Pinned source: [rust/crates/common/src/ids.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/ids.rs). Git blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`.

**Observed at the pin.** service_id supplies an identifier deliberately minted outside pure arithmetic when a service requires one.

**Implementation and preservation contract.** Preserve public format. Identifier generation is not a durable idempotency reservation, identity permission or a substitute for original replay ID.

**Acceptance and floor.** Check shape and explicit preservation when callers replay original ID; tests use no real user values.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
