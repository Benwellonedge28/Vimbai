# Department labour variance

Pinned source: [rust/crates/calculations/cost_accounting/src/labour_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/labour_variance.rs). Git blob `f02bee20fd0d1f711b3551d5543208c622e7288b`.

**Observed at the pin.** analyse_labour_variance rate=(actual−standard)×hours and efficiency=(hours−flex hours)×standard; flexes on positive outputs, idle fixed zero.

**Implementation and preservation contract.** Retain sign and fallback; no measured idle time or payroll effect.

**Acceptance and floor.** Actual rate12 standard10 hours5 fallback4 gives rate10 efficiency10 cost20; positive-output and empty cases separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
