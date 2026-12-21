# protected_sharing.rs design contract

**Contract:** TRUST7-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/protected_sharing.rs). Pinned source sampled (00860b1e6d091d4f4e123dccbd93bde1e657ffdd). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Bind exact intended action, Book, recipient and expected revision to current scope and Security decision; owner records durable outcome.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookSharingIntentChanged blocks old approval. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-003-A1

Alter recipient after review; no new approved share. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/protected_sharing.rs:34](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/protected_sharing.rs#L34).

Observed source: Pinned protected sharing source exposes a dedicated invitation operation.

Required boundary: Retain original invitation request observation and authoritative membership result independently; invitation description is not permission grant.

**File-specific proposed acceptance (NotRun):** Toy invite I1 Requested and membership outcome Unknown, preserve uncertainty without sending or accepting invitation.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/protected_sharing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/protected_sharing.rs). Start at the pinned review anchor **fn invitation_book**, line 24; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 00860b1e6d091d4f4e123dccbd93bde1e657ffdd): Dedicated sharing module handles protected handoff.

Proposed readiness behavior: Per-recipient release scope and current authorization independent of document authenticity or possession.

Revision 21, source observation at 2187ba166dcc (Git blob 00860b1e6d091d4f4e123dccbd93bde1e657ffdd): The pinned route assembles recipient and, when applicable, organization membership evidence before calling protected invitation storage.

Proposed protected behavior: Freeze intended recipient, role, Book, owner scope and accepted wrap generation under current disclosure rules. Treat invitation, claim and active grant as distinct. Re-evaluate at acceptance; a changed recipient, membership, session or key generation cannot carry the old wrap into the new state.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/protected_sharing.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Protected representation: Persist an opaque recipient-scoped receipt, invitation digest and generation, not the clear key or contact identity in audit metadata.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW03, GW07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT07, BT13, BT14, BT15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0456 · rust/apps/api-server/src/protected_sharing.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/protected_sharing.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/protected_sharing.rs.md)

Source Git blob: 00860b1e6d091d4f4e123dccbd93bde1e657ffdd. Companion SHA-256: 31901b5dc81674df6acbbb54d5c43360461646ce4b0c6cf4ce9eb59b0b5ced40.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn invitation_book, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/protected_sharing.rs#L24)
- [fn invite, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/protected_sharing.rs#L34)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
