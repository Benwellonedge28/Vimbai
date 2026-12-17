# compliance.rs

**Contract:** TRUST5-006 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/compliance.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain Book-scoped event/version semantics and attach exact authorized frontier to derived lineage/integrity views.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditFrontierIncomplete prevents complete continuity claim.

## Acceptance fixture TRUST5-006-A1

Missing event cannot be replaced by another Book event or count as verified history.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
