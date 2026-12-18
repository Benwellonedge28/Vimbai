# MIGRATION

**Contract:** TRUST5-003 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 290](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L290).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Inventory legacy authority, verify dry run and governed change; preserve signed original bytes and old read capability if new writes cannot safely roll back.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

MigrationRollbackUnsafe prevents downgrading to reader that cannot preserve issued evidence.

## Acceptance fixture TRUST5-003-A1

Issue new format opinion then attempt unsafe old reader: no truncation and rollback refuses.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
