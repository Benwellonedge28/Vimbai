# zero trust.rs

**Contract:** TRUST5-070 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/zero_trust.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Classify facade reexports by compatibility, simulation, evidence or protected evaluation boundaries. Reexports do not confer authority.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

FacadeProofUnqualified denies promotion to executable authority.

## Acceptance fixture TRUST5-070-A1

Facade and underlying simulator retain same advisory classification with zero effect dispatch.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
