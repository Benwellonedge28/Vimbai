# Common module authority and helper exports

Pinned source: [rust/crates/common/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/lib.rs). Git blob `73ad8040a697df04af553b24bb660f5b624d1a4a`.

**Observed at the pin.** Root exports currency/dates/FX/Money and shared compatibility functions such as py_round2, favorable_adverse and py_float_repr.

**Implementation and preservation contract.** Preserve import paths and separation between compatibility f64 helpers and canonical exact Money; no application logging/auth/accounting dependency.

**Acceptance and floor.** Compile public import fixtures and retain rounding/text shape checks; no dependency on domains.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
