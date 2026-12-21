# Ownership

This file owns the subscription revision reconciliation boundary in Webhooks reconciliation. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1605; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Keep original subscription lineage while retry checks current effective targeting; revoked destinations do not resume.

Reconciliation rule: Subscription reconciliation records preserve original and current descriptor editions without rewriting prior observed delivery history.

# Integration

```text
Original events, attempts and receipts from pinned scope
   ↓
webhooks/reconciliation/subscription_revision_reconciliation
   ↓
Webhook state store and operator
```

# Scalability

No semantic limit is imposed on scoped reconciliation records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for logical delivery, source cut, attempt, destination revision, known evidence grade and remaining uncertainty. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-14` (NotRun), exact verified owner master line 2956; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional historical D1 references S1 revision 1 and current S1 revision 2; preserve both references and unresolved comparison if needed.

EV89-14 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
