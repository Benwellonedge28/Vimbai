# explanation.rs

**Contract:** TRUST5-061 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/evaluation/explanation.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Produce purpose-bound explanation from exact decision receipt; restrict sensitive provenance and internal diagnostics. No re-evaluation may masquerade as historical reason.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ExplanationUnauthorized withholds restricted reason.

## Acceptance fixture TRUST5-061-A1

Decision valid and payload user-visible, but independent audit-only provenance remains private.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
