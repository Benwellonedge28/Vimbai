# Shared xtask library exports

Pinned source: [rust/xtask/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/lib.rs). Git blob `357c92e5bf738f73a7daa7ee10a0a6a5d53a38ca`.

**Observed at the pin.** Crate root exports the tooling modules used by CLI and test suites, including catalogue, policy, documentation, offline schema and workflows.

**Implementation and preservation contract.** Keep CLI and tests on the same library behavior, with external side effects confined to explicitly requested writer commands.

**Acceptance and floor.** A new gate build/test should exercise the same library helper as the CLI; prior exports remain available until approved migration.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
