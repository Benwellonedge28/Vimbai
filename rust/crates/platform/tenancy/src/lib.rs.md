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


# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/tenancy/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs). Start at the pinned review anchor **mod access**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 21, source observation at 2187ba166dcc (Git blob 036156dd2922b7d18bc0a1f57c0409e084d1b9f7): The crate exposes access and organisation, used by API scope gates.

Proposed protected behavior: Expose authoritative association and eligible membership facts for a named cut. Do not issue identity sessions, duplicate Permission definitions, or own Book storage, key distribution, or journal treatment. Consumers request evidence rather than editing association themselves.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

Observed pinned source `rust/crates/platform/tenancy/src/lib.rs:14` (`pub mod organisation;`): Tenancy root declares organization and access modules separately.

Reconciliation rule: Organization membership metadata and access decisions remain distinct record classes; a module declaration cannot establish permission.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/tenancy/src/lib.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Protected representation: Version scope readback and typed association kinds; preserve old role labels on legacy projections.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Synthetic membership reference M and deny record D share Book scope; view retains M as membership and D as recorded decision.

Proposed acceptance IDs BT01, BT02, BT07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F1692 · rust/crates/platform/tenancy/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs.md)

Source Git blob: 036156dd2922b7d18bc0a1f57c0409e084d1b9f7. Companion SHA-256: 61dd15d69967f95070f48b82a95a143ef6b81f73f40cfbb775e64823870a94c1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml): vimbai_tenancy. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod access, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs#L13)
- [mod organisation, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/src/lib.rs#L14)

### Implementation boundary

**Preserve:** ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
