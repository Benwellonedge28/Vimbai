# security model

**Contract:** TRUST5-032 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2067](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2067).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Require current protected decision before sensitive verification, disclosure or irreversible state change.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityProtectionUnqualified prevents release.

## Acceptance fixture TRUST5-032-A1

Revoke policy between intake and release: zero new protected outputs or effects.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
