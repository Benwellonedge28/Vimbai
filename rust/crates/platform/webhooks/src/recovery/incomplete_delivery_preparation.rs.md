# Ownership

This file owns the incomplete delivery preparation boundary in Webhooks recovery. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact repository placement verified against pinned master line 1635; planned design only, not implementation evidence.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Resume from prepared digest only if scope and active destination still qualify; never retry by copying old credentials.

Reconciliation rule: Preparation observation distinguishes missing revision or payload descriptor from actual external attempt.

# Integration

```text
Persisted state and fenced recovery claim
   ↓
webhooks/recovery/incomplete_delivery_preparation
   ↓
Dispatch scheduler and evidence verifier
```

# Scalability

No semantic limit is imposed on scoped recovery records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for recovery revision, claim generation, immutable delivery identity and last durable proof. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

File-specific proposed acceptance (NotRun): Synthetic delivery already has scope but missing content revision; record incomplete preparation, no attempt.

EV89-14 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
