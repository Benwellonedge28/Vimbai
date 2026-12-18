# domain boundaries

**Contract:** TRUST5-026 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2058](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2058).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Own economic participants and provenance, not authentication, affiliation, keys, roles or Ledger Core effects.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

DomainIdentityNotAuthorization when subject proof is used as credential.

## Acceptance fixture TRUST5-026-A1

Verified party without login and authenticated principal without proof remain distinct.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
