# lib.rs design contract

**Contract:** TRUST7-126 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export qualified subscription and event surfaces without automatic effects or ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventTransportUnqualified refuses affected route. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-126-A1

Creating broker does not create event or notification. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Keep transport modules separate from business owners

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b35786f33f4d9d8772068194ac7f0501259c7c8b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Events facade

**Typed input and preconditions:** Requested capability, EventId and owner/transport receipt; pinned exports broker, bus, realtime and sockets..

**Required result:** Preserve module exports; publish typed advisory, originated and delivered states from appropriate evidence owners, prefer fault-isolated composition.

**Failure/no-effect boundary:** Facade exports alone prove no deployed broker, endpoint scheduling or business correctness.

**Acceptance cases (NotRun):**

- B111-05-A: Process-local mode works without configured broker and remains tagged no cross-pod evidence.
- B111-05-B: Bus event and claimed consumer effect with no domain confirmation remains unknown for that effect.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/events/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs). Start at the pinned review anchor **mod broker**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/events/src/lib.rs:16` (`pub mod broker;`): The events facade defines broker separately from event and realtime modules.

Revision 65 source observation at 2187ba166dcc (blob b35786f33f4d9d8772068194ac7f0501259c7c8b): Broker, events, realtime, sockets are exported separately.

Proposed qualified behavior: Unique qualified producer/consumer state and scope above adapters. Planned directory modules require explicit migration of flat layout.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep original identity and ordering; transport, job result and owner effect are independent.

Reconciliation rule: Keep event record state and broker observation result separate at facade boundary; a module export cannot establish consumer processing.

# Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/platform/events/src/lib.rs
   ↓
effect owner or authorized recovery reader
```

# Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Provide mock event ID listed and broker result unavailable; facade reports distinct outcomes and no assumed consumer result.

Proposed acceptance IDs ECX04, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1655 · rust/crates/platform/events/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs.md)

Source Git blob: b35786f33f4d9d8772068194ac7f0501259c7c8b. Companion SHA-256: 1d41d38e4dff4ae228025fa0cfbb19967d99b9b315b34a4c794d6eda6c8736d9.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml): vimbai_service_events. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod broker, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs#L16)
- [mod events, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs#L17)
- [mod realtime, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/lib.rs#L18)

### Implementation boundary

**Preserve:** Keep original identity and ordering; transport, job result and owner effect are independent.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
