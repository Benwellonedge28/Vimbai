# Divestiture estimate and retained interest

Pinned source: [rust/crates/calculations/group_accounting/src/divestiture.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/divestiture.rs). Git blob `a18593b54ffcfd17229055ae062825c8f0015641`.

**Observed at the pin.** evaluate integrates net proceeds, carrying net of goodwill and retained fair value; still derecognizes full carrying value on retained-interest branch.

**Implementation and preservation contract.** Preserve compatibility estimates but detect known unbalanced suggested legs and bar them from Ledger owner path.

**Acceptance and floor.** Proceeds120 costs10 carrying100 goodwill5 gives gain15; retained fair value20 adds modeled20, separately reject unbalanced proposal.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
