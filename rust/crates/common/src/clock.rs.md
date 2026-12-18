# Clock fallback helper

Pinned source: [rust/crates/common/src/clock.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/clock.rs). Git blob `2858d2374a63c5dc1ac3c868957adfd5762f9af5`.

**Observed at the pin.** unix_seconds and unix_microseconds expose optional wall-clock values; moment is for stamping inputs with no explicit time.

**Implementation and preservation contract.** Keep real-clock stamping separate from deterministic economic calculation and injected fixture time; elapsed and ordering assumptions require independent clocks.

**Acceptance and floor.** Epoch conversions, absent versus supplied timestamp caller tests, and no requirement of monotonic wall clock.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
