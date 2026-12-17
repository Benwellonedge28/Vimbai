# quorum policy.rs

**Contract:** TRUST5-049 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/approvals/quorum_policy.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Choose applicable versioned quorum profile from exact scope and operation class, validate qualified distinct evidence without duplicate counting.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

QuorumUnmet or QuorumPolicyUnqualified withholds executability.

## Acceptance fixture TRUST5-049-A1

Three submissions include duplicate approver; evaluated count remains two and threshold three fails.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
