# identity authority model

**Contract:** TRUST5-029 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2060](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2060).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Version enrolled issuer and authorized claim namespaces, reviewer authority, validity and withdrawal.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityIssuerRevoked blocks current publication.

## Acceptance fixture TRUST5-029-A1

Rotate relevant issuer trust after ingestion; original historical data retained and pending result requires new proof.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
