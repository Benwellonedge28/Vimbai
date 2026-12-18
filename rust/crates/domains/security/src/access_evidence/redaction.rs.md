# redaction.rs

**Contract:** TRUST5-041 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/redaction.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Apply approved scope and field disclosure before producing any public projection, derived count or child reference. Distinguish no returned data from unknown state privately.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

RedactionPolicyUnavailable withholds projection.

## Acceptance fixture TRUST5-041-A1

Same exact evidence revision gives high-privilege full authorized fields and constrained caller no restricted field metadata.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
