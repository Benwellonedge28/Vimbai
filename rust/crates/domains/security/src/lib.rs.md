# lib.rs

**Contract:** TRUST5-063 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve exported module and qualified protected entry points; make explicit distinction from compatibility/simulation exports.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ProtectedSecurityProfileUnqualified despite module presence.

## Acceptance fixture TRUST5-063-A1

Inventory legacy versus protected entry points without marking D4 or effect readiness.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
