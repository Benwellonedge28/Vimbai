# fail secure.rs

**Contract:** TRUST5-065 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/fail_secure.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

During degraded recovery publish only claims proven for qualified scopes; keep verified prior results separate from current writability and unresolved outcomes.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

RecoveryProfileUnavailable blocks protected action or disclosure that cannot be proven.

## Acceptance fixture TRUST5-065-A1

Lose policy source during recovery; unrelated admitted status remains observable without inventing positive decisions.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
