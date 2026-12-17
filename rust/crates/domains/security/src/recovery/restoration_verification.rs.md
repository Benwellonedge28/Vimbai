# restoration verification.rs

**Contract:** TRUST5-066 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/restoration_verification.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Require complete scoped manifests, checked integrity, current authority and original outcome resolution before making recovered data authoritative.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

RestorationEvidenceIncomplete leaves old active pointer unchanged.

## Acceptance fixture TRUST5-066-A1

Remove a required chunk with rest of manifest intact; no recovery cutover.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
