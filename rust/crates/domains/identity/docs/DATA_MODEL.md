# DATA MODEL

**Contract:** TRUST5-016 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2114](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2114).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Separate scoped subject, identifier, profile, relationship, evidence and assertion revisions with issuer, effective and recorded times.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityScopeMismatch cannot be repaired through equal label.

## Acceptance fixture TRUST5-016-A1

Import same-name records and preserve separate IDs and historical provenance.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
