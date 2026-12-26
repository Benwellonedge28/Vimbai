# write.rs design contract

**Contract:** TRUST6-024 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/write.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check expected entity and authority versions with typed payload inside owner transaction before publication.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseEffectUnknown is not safe to retry as fresh operation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-024-A1

Lost ACK under committed write resolves original identity and effect count stays one. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Request echo versus confirmed write evidence

### Ownership

This file owns compatibility response enrichment after a provider create result.

### Does not own

This file does not own transaction capability certification and durable posting receipts.

### Invariants

The supplied request fills only missing reply fields; explicit provider null remains unchanged. Request-filled data is compatibility echo and cannot be used as independent receipt evidence.

### Integration

~~~text
Scoped Graph create call
   ↓
Request echo versus confirmed write evidence
   ↓
Legacy service consumers and posting admission
~~~

### Scalability

Preserve ordinary response behavior under configured payload limits; do not require unbounded retention of echo payload.

### Determinism

On matching request and provider readback, fill absent keys only; do not overwrite an explicit provider value.

### Resource safety

Propagate create failure before echoing anything, and decline protected admission when only generic Graph create is supported.

### Errors

Preserve create errors; distinguish unsupported atomic receipt from absent optional echo fields.

### Serialization

Differentiate missing keys, explicit null and exact values. Keep echo fields separate from a receipt in any qualified projection.

### Testing

Proposed; NotRun. Use a Graph provider with generic create only. Ordinary remember preserves provider null and supplies absent echo data; protected posting requiring atomic receipt is refused before any additional create.

Provenance: pinned owner source, line 24; original design case `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#DB110-01`.

---

## Reconciled contract: rust/crates/adapters/database/src/write.rs

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/adapters/database/src/write.rs

Status: D2 candidate; local unclaimed design draft. Target D4.
Source commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `04dc40e8ec93f7c924a1f380620931fb4ae7b1dd`. Full source inspected in Batch 368. Proposed contracts below are not implemented or frozen.

### Ownership and evidence
`store_record<G: Graph + ?Sized>(graph: &G, scope: &BookScope, kind: RecordKind, body: Value) -> Result<Value, StoreError>` calls `Records::create` and `created_record`. `remember` clones request and fills missing response fields from it. These are single-record helpers, not evidence of a multi-record atomic transaction. Echoed fields are not proof of persistence. Owns write response projection only; Graph/Records own persistence, identity owns credential semantics.

### Proposed contract
Retain compatibility helper for non-sensitive legacy responses only after caller audit. Introduce typed committed receipt projection at existing storage authority, not a second transaction engine. Conceptual `project_committed(receipt: &CommittedRecord, projection: &ResponseProjection) -> Result<Value, StoreError>` accepts only persisted values and explicitly authorized public fields. `CommittedRecord` must originate from successful commit, cannot be deserialized from caller input. Distinguish request echo metadata from persisted state in versioned wire contract. Never use `remember` for credentials, grants, challenges, audit evidence or financial posting receipts. No secret in response, debug or error. Scope is trusted and immutable; enforce record kind and scope at storage boundary. Unknown commit outcome returns indeterminate with operation ID; retry queries durable receipt before repeating. No successful receipt on partial write. Configurable size and concurrency budgets; no silent truncation. Atomic challenge consumption, session issuance and audit outbox require actual backend transaction proof, not chained helper calls. Offline same invariants; replicas must not redeem same challenge independently.

### Acceptance and freeze
WR01 persisted fields match readback. WR02 omitted request field never appears as committed evidence. WR03 sensitive fields excluded. WR04 cross-scope write refused. WR05 failed commit yields no receipt. WR06 ambiguous commit resolved by idempotent lookup. WR07 oversized input rejected without mutation. WR08 concurrent redemption at most one success. WR09 audit failure rolls back protected mutation. WR10 adapter parity across supported backends. Freeze blocked by Graph/Records, backend and caller inspection; no new transaction API asserted to exist.
