# xtask command dispatch

Pinned source: [rust/xtask/src/main.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/main.rs). Git blob `088a1f1cb0dda586856de54e8be842cb56e71e24`.

**Observed at the pin.** The match arms route catalog, owners, OpenAPI check/generation, domains, Flutter, manifests, roadmap and other commands with distinct problem/result handling.

**Implementation and preservation contract.** Preserve existing command names, output intent and write/check distinction; new commands need explicit dispatch plus help and test entries.

**Acceptance and floor.** Unsupported command does not act as successful verification; known check mode does not overwrite generated artifacts.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
