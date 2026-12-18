# concurrency model

**Contract:** TRUST5-025 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2065](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2065).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Fence state changes by expected scoped revision and original operation identity.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityResultUncertain requires original lookup.

## Acceptance fixture TRUST5-025-A1

Race two changes and lose winning reply; one effect and one durable original outcome.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
