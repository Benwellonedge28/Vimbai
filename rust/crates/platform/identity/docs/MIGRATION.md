# MIGRATION

**Contract:** TRUST5-099 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2611](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L2611).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Map stable account IDs, scoped revocations and verified session generations; require precise equivalence or qualified recovery for unmapped legacy credentials.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityMigrationUnqualified prevents guessing unknown issuer or credential format.

## Acceptance fixture TRUST5-099-A1

Rollback retains revoked state and does not revive older session.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 117 implementation handoff

Restores carry revocation history; generation evidence cannot substitute for current session authorization. [Cutover implementation handoff](../../../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
