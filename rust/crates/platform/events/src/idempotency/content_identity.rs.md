# Ownership

This file owns the content identity boundary in Events idempotency. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1237; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Digest canonical semantic content under the declared schema; do not hash mutable delivery timestamps into the logical identity.

Reconciliation rule: A local history identity descriptor records the declared event content reference separately from its event or delivery identity.

# Integration

```text
Scoped event/attempt identities and semantic digest
   ↓
events/idempotency/content_identity
   ↓
Publication, delivery and consumer owners
```

# Scalability

No semantic limit is imposed on scoped idempotency records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for key kind, qualified scope, payload digest, record revision and expiry authority. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-06` (NotRun), exact verified owner master line 3667; [owner master](../../PLATFORM-EVENTS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional content reference C1 on distinct event IDs E1 and E2; preserve all identities without collapsing events merely by shared reference.

EV89-06 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
