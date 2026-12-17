# provisional evidence.rs

**Contract:** TRUST5-064 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/offline_security/transactions/provisional_evidence.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Label locally observed and staged facts without granting post or current authorization. Bind scoped original operation and device generation to later reconciliation.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

OfflineEvidenceInsufficient for protected settled claim.

## Acceptance fixture TRUST5-064-A1

Locally persisted financial draft with valid device proof remains provisional until owner evidence appears.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
