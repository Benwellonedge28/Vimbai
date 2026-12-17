# lib.rs

**Contract:** TRUST5-008 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve the audited crate facade and unsafe-code prohibition. Route effects to owning services; no parallel audit store hidden at root.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditCapabilityUnavailable blocks optional unsupported path.

## Acceptance fixture TRUST5-008-A1

Unqualified verifier causes typed refusal and no unrelated fallback.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
