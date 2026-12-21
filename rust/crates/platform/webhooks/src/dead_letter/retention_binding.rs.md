# Ownership

This file owns the retention binding boundary in Webhooks dead_letter. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact repository placement verified against pinned master line 1331; planned design only, not implementation evidence.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Keep uncertain attempts recoverable under approved retention horizon; after expiration surface evidence unavailable without fabricating result.

Reconciliation rule: Retention descriptor distinguishes archived failure evidence from deleted or resolved business state.

# Integration

```text
Redacted failing attempt evidence
   ↓
webhooks/dead_letter/retention_binding
   ↓
Authorized remediation and retention operator
```

# Scalability

No semantic limit is imposed on scoped dead letter records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for delivery/attempt references, reason kind, review state, scope and retention revision. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

File-specific proposed acceptance (NotRun): One dead-letter observation archived and no owner result; archive observed, original result unknown.

EV89-13 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
