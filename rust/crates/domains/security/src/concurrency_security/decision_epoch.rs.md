# decision epoch.rs

**Contract:** TRUST5-052 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/concurrency_security/decision_epoch.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Expose monotone decision epoch for scoped effect consumers; defer actual effect fencing to the approved commit boundary.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

DecisionEpochStale prevents irreversible dispatch.

## Acceptance fixture TRUST5-052-A1

Evaluate at epoch A, advance epoch independently, attempt conditional publish with A; no effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
