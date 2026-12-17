# legacy evaluation.rs

**Contract:** TRUST5-050 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/compatibility/legacy_evaluation.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve first-match for historical compatibility simulation and report declared provenance only; do not upgrade to protected decision.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

CompatibilityOnly cannot satisfy current authorization.

## Acceptance fixture TRUST5-050-A1

Old fixture returns equivalent advisory result; effect handoff using only advisory result does not dispatch.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
