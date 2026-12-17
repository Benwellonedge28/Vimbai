# COMPATIBILITY

**Contract:** TRUST5-001 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 291](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L291).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Qualify request, stored evidence and signed interchange versions separately; preserve independent historical readers.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

UnsupportedAuditProfile refuses a mandatory unknown signed-envelope feature without misclassifying it as invalid evidence.

## Acceptance fixture TRUST5-001-A1

Old reader encounters unrecognized critical feature; result is unsupported, not signature invalid.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
