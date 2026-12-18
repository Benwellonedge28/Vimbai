# evidence model

**Contract:** TRUST5-027 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2061](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2061).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Bind immutable source revision, issuer, scope and verification reference; documents remain under original custodian.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

EvidenceRevisionUnknown cannot resolve latest by default.

## Acceptance fixture TRUST5-027-A1

Replace uploaded document; previous proof is historically referenceable but no longer current.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
