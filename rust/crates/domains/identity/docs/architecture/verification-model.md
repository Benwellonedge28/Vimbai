# verification model

**Contract:** TRUST5-034 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2062](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2062).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Bind each request to exact evidence, authorised reviewer, purpose, policy and disposition. Preserve limitations and dates.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

VerificationEvidenceUnavailable cannot yield verified success.

## Acceptance fixture TRUST5-034-A1

Response arrives after evidence withdrawal; no promotion on stale result.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
