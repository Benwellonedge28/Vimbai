# lib.rs

**Contract:** TRUST5-119 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Publish tenant and organisation facade without exposing storage internals; typed context includes authoritative scope and revision; imported names remain compatibility only.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

TenantFacadeProfileUnsupported cannot default to global scope.

## Acceptance fixture TRUST5-119-A1

Legacy read adapter and new scoped read return equivalent authorised meaning; collision across tenant does not widen access.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
