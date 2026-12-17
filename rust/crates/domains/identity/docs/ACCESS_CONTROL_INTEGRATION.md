# ACCESS CONTROL INTEGRATION

**Contract:** TRUST5-013 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2120](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2120).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Expose scoped typed identity facts with provenance; their use is governed by Access Control and Security, never a direct grant.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

ScopedIdentityFactStale cannot satisfy required authority.

## Acceptance fixture TRUST5-013-A1

Revoke authority and confirm no protected operation based on cached fact.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
