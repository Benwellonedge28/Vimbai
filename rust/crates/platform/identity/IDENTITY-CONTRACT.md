# IDENTITY CONTRACT

**Contract:** TRUST5-089 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 251](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L251).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Issue scoped versioned principal, factor, assurance and session evidence. Security/Access Control decide effects; Domain Identity owns economic verification.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityEvidenceUnknown cannot grant authentication or access.

## Acceptance fixture TRUST5-089-A1

Authenticated caller with denied Book write yields zero effects.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
