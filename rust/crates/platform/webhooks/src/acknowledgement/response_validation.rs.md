# Ownership

This file owns the response validation boundary in Webhooks acknowledgement. Its planned source is listed in the [owning master](../../WEBHOOKS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1247; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Check receipt identity and expected profile before advancing; distinguish no evidence, unknown profile and contradictory receipt.

Reconciliation rule: An acknowledgment validation observation classifies supplied fictional response-stage evidence separately from recipient processing result.

# Integration

```text
External destination response and expected receipt profile
   ↓
webhooks/acknowledgement/response_validation
   ↓
Webhook status and consumer-proof resolver
```

# Scalability

No semantic limit is imposed on scoped acknowledgement records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for delivery identity, request digest, receipt grade, responder context, and sanitized proof reference. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-10` (NotRun), exact verified owner master line 2952; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read hypothetical response recorded as transport accepted with no processing reference; show transport observation and processing unknown, no live request.

EV89-10 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
