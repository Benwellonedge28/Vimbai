# Environment name fixture coverage

Pinned source: [rust/xtask/tests/env_settings.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/env_settings.rs). Git blob `9945afb470a44d1cb710991cbdc923b104ebbfbd`.

**Observed at the pin.** Tests parse both supported environment styles, respect indentation, include quoted names from supported languages and reject empty scan/stale exceptions.

**Implementation and preservation contract.** Do not access live secret values. Keep exact owner exception scope and distinguish declarations from actual configuration.

**Acceptance and floor.** Configured name with no reader fails; deliberately external consumed name requires live exemption justification.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
