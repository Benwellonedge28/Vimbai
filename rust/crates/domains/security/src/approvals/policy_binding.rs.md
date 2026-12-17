# policy binding.rs

**Contract:** TRUST5-048 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/approvals/policy_binding.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind approval to policy identifier, governing edition and generation. Recheck affected decision after policy change instead of treating old revision as current.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

ApprovalPolicyMismatch causes re-evaluation or renewed approval.

## Acceptance fixture TRUST5-048-A1

Policy changes while approval pending: previously satisfied obligation does not auto-publish.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
