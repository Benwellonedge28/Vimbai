# protected journal.rs

**Contract:** TRUST5-074 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/src/protected_journal.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind prepared intent, approvals and current Security decision to exact Book and journal payload; the existing authorized downstream owner posts and issues outcome.

## Boundary

Workflow owns process state; Runtime coordinates work and effect owners confirm actual outcomes.

## Failure

ProtectedJournalDecisionStale refuses dispatch; uncertain prior outcomes are resolved independently.

## Acceptance fixture TRUST5-074-A1

Change proposed exact Money after approval; no write. Retry original through lost reply with exactly one confirmed post.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
