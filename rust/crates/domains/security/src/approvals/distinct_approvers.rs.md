# distinct approvers.rs

**Contract:** TRUST5-044 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/approvals/distinct_approvers.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Deduplicate approvers by authoritative stable principal under frozen evidence; retain delegation context and per-role conditions.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ApproverDistinctnessUnverified never satisfies quorum.

## Acceptance fixture TRUST5-044-A1

Same human with two aliases cannot satisfy two-approver requirement; two qualified distinct principals can.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
