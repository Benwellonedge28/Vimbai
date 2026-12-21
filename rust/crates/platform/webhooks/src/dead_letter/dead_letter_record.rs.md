# Ownership

This file owns the dead letter record boundary in Webhooks dead_letter. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1324; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Store stable delivery reference, last attempt classification and pointer to original event without copying protected payload.

Reconciliation rule: A local dead-letter record retains original delivery identity and observed failure category separately from any correction or replay outcome.

# Integration

```text
Redacted failing attempt evidence
   ↓
webhooks/dead_letter/dead_letter_record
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

Historical named case `EV89-13` (NotRun), exact verified owner master line 2955; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional DL1 referring D1 failed observation, no correction evidence; show failure and unresolved correction.

EV89-13 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
