# rule.rs

**Contract:** TRUST5-079 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/src/rule.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate rule identity, scope, typed condition and expected revision; preserve approval obligation in projected outcome.

## Boundary

RBAC and ABAC supply facts, not a replacement Security authority or effect receipt.

## Failure

AbacRuleInvalid prevents activation and keeps current policy.

## Acceptance fixture TRUST5-079-A1

Switch organisation in staged update and verify original version stays active.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
