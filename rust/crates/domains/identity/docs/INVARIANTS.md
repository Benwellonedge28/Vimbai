# INVARIANTS

**Contract:** TRUST5-020 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2115](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2115).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Validate exact scope, evidence immutability, explicit verification, authority separation and original-effect identity before publication.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityInvariantViolation leaves prior records intact.

## Acceptance fixture TRUST5-020-A1

Cross-scope replay and stale evidence cannot publish; race has one durable winner.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
