# OFFLINE INTEGRATION

**Contract:** TRUST5-021 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2122](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2122).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Retain provisional identity assertions with exact origin and revalidate current evidence at reconciliation.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

OfflineIdentityEvidenceUnqualified cannot mint remote assurance.

## Acceptance fixture TRUST5-021-A1

Staged identity change with revoked evidence stays unqualified after reconnect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
