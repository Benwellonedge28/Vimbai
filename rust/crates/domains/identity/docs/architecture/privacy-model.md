# privacy model

**Contract:** TRUST5-031 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2064](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2064).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Minimize purpose-scoped disclosure, route protected evidence through owner, and exclude raw contents and sensitive identifiers from generic diagnostics.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityProjectionDenied returns uniform boundary.

## Acceptance fixture TRUST5-031-A1

Known hidden identity and unknown identity produce equivalent public refusal.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
