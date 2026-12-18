# DEPENDENCY CONTRACT

**Contract:** TRUST5-017 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2113](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2113).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Admit qualified Documents, Security, persistence and verifier interfaces under explicit profile and purpose. Keep auth, financial writes and role authority external.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityProviderUnqualified prevents a silent substitute.

## Acceptance fixture TRUST5-017-A1

Remove evidence provider and show identity status remains unresolved, not verified.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
