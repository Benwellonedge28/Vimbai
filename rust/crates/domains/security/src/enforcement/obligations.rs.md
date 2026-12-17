# obligations.rs

**Contract:** TRUST5-056 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/enforcement/obligations.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Maintain each required obligation and authorized proof, evaluate completeness at exact operation binding and report outstanding generically to callers.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ObligationProofMismatch leaves gate unresolved.

## Acceptance fixture TRUST5-056-A1

Approve operation A then bind proof to B; no positive admission for B.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
