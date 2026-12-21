# Ownership

This file owns the checkpoint recovery boundary in Webhooks recovery. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact repository placement verified against pinned master line 1637; planned design only, not implementation evidence.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Restore cursor from independently checked proof with exact subscription and partition; never derive it from delivery count.

Reconciliation rule: Checkpoint recovery report preserves original checkpoint ID and recovered coverage, independent of external delivery.

# Integration

```text
Persisted state and fenced recovery claim
   ↓
webhooks/recovery/checkpoint_recovery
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

File-specific proposed acceptance (NotRun): A fixture restores two local entries but third omitted from archive; record incomplete coverage.

EV89-14 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
