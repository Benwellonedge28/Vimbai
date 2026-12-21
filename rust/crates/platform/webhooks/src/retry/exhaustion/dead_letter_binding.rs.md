# Ownership

This file owns the exhaustion → dead letter binding boundary in Webhooks retry. Its planned source is listed in the [owning master](../../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 1214; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Create one restricted dead-letter case per exhausted delivery after recording failure class; no raw credential in record.

Reconciliation rule: An observed exhaustion record references separately supplied dead-letter history metadata; neither proves later correction.

# Integration

```text
Qualified transport or processing observation
   ↓
webhooks/retry/exhaustion/dead_letter_binding
   ↓
Runtime scheduler and authorized delivery store
```

# Scalability

No semantic limit is imposed on scoped retry records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for stable logical delivery, attempt, failure class, retry revision, clock source and not-before. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-09` (NotRun), exact verified owner master line 2951; [owner master](../../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional exhausted D1 with observed linked DL1 and no resolution; expose both references and unresolved correction.

EV89-09 (NotRun), defined in the [owning master](../../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
