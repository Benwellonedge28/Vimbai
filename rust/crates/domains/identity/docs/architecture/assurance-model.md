# assurance model

**Contract:** TRUST5-024 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2063](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2063).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Derive purpose-bound grade only from currently verified required evidence and governing scheme edition.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

AssuranceEvidenceExpired cannot qualify.

## Acceptance fixture TRUST5-024-A1

Expire one proof and retain old historical grade while refusing new use.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
