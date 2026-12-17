# Instrument and modeled loss inputs

Pinned source: [rust/crates/calculations/ifrs/src/instruments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/instruments.rs). Git blob `8e0c5944060062c087e671ad3e16656578d55633`.

**Observed at the pin.** classify_and_measure derives SPPI label from derivative type and business model from category; stage amounts use Common Money and largest modeled amount drives impairment.

**Implementation and preservation contract.** Preserve stage multipliers and labels. Category and fixed fair-value proxy do not verify instrument facts or authorize posting.

**Acceptance and floor.** Carrying100 with stage3 loss-given-default0.40 yields modeled40, leaves60; compare stages and derivative flag.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
