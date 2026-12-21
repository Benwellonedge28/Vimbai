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
