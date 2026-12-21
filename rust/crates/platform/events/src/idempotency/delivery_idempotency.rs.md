# Ownership

This file owns the delivery idempotency boundary in Events idempotency. Its planned source is listed in the [owning master](../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1235](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1235).

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Deduplicate event plus subscription plus delivery generation; record transport attempts separately.

**File-specific invariant:** Delivery records preserve original logical delivery reference and distinct attempt references independent of actual repeated delivery or owner result. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
Scoped event/attempt identities and semantic digest
   ↓
events/idempotency/delivery_idempotency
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

EV89-06 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.

**File-specific proposed acceptance (NotRun):** D1/A1 and D1/A2 observations preserve original D1, no new attempts or outcome.

Original acceptance trace: `EV89-06`. This is design qualification only; execution and owner acceptance remain NotRun.
