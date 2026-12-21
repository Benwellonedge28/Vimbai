# mod.rs design contract

**Contract:** TRUST10-101 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose distinct qualified key lifecycle stages and transitions; do not conflate known metadata, use permission and physical provider state.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

KeyLifecycleTransitionUnsupported leaves existing generation active. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-101-A1

Archival receipt alone cannot reactivate retired runtime authority. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/key_policy/lifecycle/mod.rs:3](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs#L3).

Observed source: The pinned source declares these direct file modules: archival_requirements (pub), destruction_requirements (pub), generation_requirements (pub), revocation_requirements (pub), rotation_requirements (pub). Their declared visibility is preserved. This source observation is not approval of the pending governing Security contract or feature acceptance.

Required boundary: The src/key_policy/lifecycle/mod interface inventory must preserve each pinned direct declaration and its visibility alongside its owner-local design, without importing a new parallel module root, broadening visibility, creating a runtime effect or inferring that any governing policy is active. Source mapping and runtime qualification are independent.

**File-specific proposed acceptance (NotRun):** Proposed isolated declaration-inventory fixture: compare src/key_policy/lifecycle/mod with its 5 pinned direct names and visibility labels; removing rotation_requirements or changing its pub visibility produces an explicit interface mismatch. Restoring the precise inventory qualifies only declaration comparison; runtime behavior and governing authority remain NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns declared module wiring and exports in [`rust/crates/domains/security/src/key_policy/lifecycle/mod.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs). Start at the pinned review anchor **mod archival_requirements**, line 3; an anchor is not a verified runtime effect.

## Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/key_policy/lifecycle/mod.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

## Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Expose delegated versioned types; do not create a second serialization authority.

## Testing

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1325 · rust/crates/domains/security/src/key_policy/lifecycle/mod.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs.md)

Source Git blob: 9411bb4c83fa3785cb4f2593bfbe6280292f378f. Companion SHA-256: 8311eb1bddaa8b414abd188adfbcd1ca5a82e9499e38fbec1a8435a80a92fa4f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: module or composition root. Static source verified; runtime NotRun.

#### Review anchors

- [mod archival_requirements, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs#L3)
- [mod destruction_requirements, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs#L4)
- [mod generation_requirements, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/key_policy/lifecycle/mod.rs#L5)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
