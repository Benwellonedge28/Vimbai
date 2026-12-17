# sampling.rs

**Contract:** TRUST5-009 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/sampling.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Keep sampling pure with qualified exact population, parameters and method. Caller-level evidence workflow records outputs, not hidden sampler storage.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

SamplingPopulationIncomplete prevents draw.

## Acceptance fixture TRUST5-009-A1

99 verified members from required 100 refuse; exact supported sealed population reproduces draw under declared seed.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
