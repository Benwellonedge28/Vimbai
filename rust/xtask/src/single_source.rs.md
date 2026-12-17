# Canonical ageing bands

Pinned source: [rust/xtask/src/single_source.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/single_source.rs). Git blob `edabd5bf95818770de86e62eaa74bb15bb40dd6c`.

**Observed at the pin.** bands_declared_more_than_once scans Rust declarations against the canonical Accounting ageing source.

**Implementation and preservation contract.** Preserve canonical owner and separate static declaration duplicates from numerical parity across consumers.

**Acceptance and floor.** Canonical-only declaration passes; duplicated declaration outside owner reports; consumer cut boundary tests remain separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
