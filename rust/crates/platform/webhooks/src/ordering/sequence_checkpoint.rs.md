# Ownership

This file owns the sequence checkpoint boundary in Webhooks ordering. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1299; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Derive the advanceable position from qualified acknowledgment up to the contiguous sequence, not last transmitted.

Reconciliation rule: A sequence checkpoint read retains original sequence identity and observed covered positions, with remaining coverage explicit.

# Integration

```text
Versioned destination scope and ordered source proofs
   ↓
webhooks/ordering/sequence_checkpoint
   ↓
Dispatch claims and delivery status views
```

# Scalability

No semantic limit is imposed on scoped ordering records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for subscription scope, policy, qualified source sequence, current generation, approved gap evidence. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-12` (NotRun), exact verified owner master line 2954; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional checkpoint C1 for sequence S1 through position 3; later positions unobserved remain unknown.

EV89-12 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
