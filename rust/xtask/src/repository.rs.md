# Shared repository file walk and publication helper

Pinned source: [rust/xtask/src/repository.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/repository.rs). Git blob `bcc0b0c0b551d75eafc72e7be9b52cba3cbbd377`.

**Observed at the pin.** files walks and sorts paths using common skipped build directories; write_atomic is the explicit output helper.

**Implementation and preservation contract.** Keep walk exclusions and deterministic ordering; separate atomic single-output replacement from multi-file transaction or run receipt.

**Acceptance and floor.** Ignored build directory is not scanned, two traversal orders agree, and simulated write failure does not qualify publication.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
