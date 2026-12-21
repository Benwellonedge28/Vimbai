# Ownership

This file owns the recovery execution binding boundary in Webhooks recovery. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1639](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1639).

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Use Runtime admission and fencing for workers without taking over Events or destination state authority.

**File-specific invariant:** Owner-local read/record boundary preserves original recovery intent record and supplied result/checkpoint evidence pointer; catalogue never executes recovery. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
Persisted state and fenced recovery claim
   ↓
webhooks/recovery/recovery_execution_binding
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

EV89-14 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.

**File-specific proposed acceptance (NotRun):** Two mock recovery records share title, only one links supplied checkpoint result for exact operation. Reader preserves unknown status and no action.

Original acceptance trace: `EV89-14`. This is design qualification only; execution and owner acceptance remain NotRun.
