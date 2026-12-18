# reason codes.rs

**Contract:** TRUST5-040 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/reason_codes.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Assign stable machine-readable meaning independently from translated display text; redact internal detailed codes by disclosure profile.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

UnknownReasonCode remains unrecognized, never mapped to Permit.

## Acceptance fixture TRUST5-040-A1

Reader understands known denial reason; unknown remote code remains unqualified without granting an effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
