# subject model

**Contract:** TRUST5-033 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2059](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2059).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Distinguish stable scoped participant kind and ID from aliases, credentials and roles. Preserve identity across display rename.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityMatchAmbiguous creates no implicit merge.

## Acceptance fixture TRUST5-033-A1

Two participants with same name remain distinct before and after rename.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
