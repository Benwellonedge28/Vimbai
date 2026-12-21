# Ownership

This file owns the outcomes → failed boundary in Events delivery. Its planned source is listed in the [owning master](../../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact planned placement: [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1128; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Record definite rejection or failed-before-send evidence; ambiguous sends are not safely retryable failures.

Reconciliation rule: A failed delivery observation preserves original delivery reference and observed issue independently of any unknown downstream result.

# Integration

```text
Scoped published event and subscription revision
   ↓
events/delivery/outcomes/failed
   ↓
Transport adapter and consumer evidence resolver
```

# Scalability

No semantic limit is imposed on scoped delivery records. Use configurable native worker, byte and retention budgets; preserve durable progress under backpressure without silently truncating required evidence.

# Determinism

Use stable scoped identity, versioned policy and explicitly ordered evidence. Time, response arrival and generated attempt IDs cannot change the logical delivery identity.

# Resource safety

Use Safe Rust. Reserve bounded memory before admitting payloads, release claims exactly once, perform external waits outside write locks and do not write private event payloads or credentials into diagnostic output.

# Errors

Distinguish policy rejection, conflicting identity, unsupported guarantee, temporary failure and unresolved owner outcome. Never retry a possibly applied effect using a fresh logical key.

# Serialization

Use versioned typed fields for event ID, subscription, generation, logical delivery ID, attempt ID, and acceptance kind. Preserve unknown separately from negative evidence; payload/evidence references remain scoped and immutable.

# Testing

Historical named case `EV89-04` (NotRun), exact verified owner master line 3665; [owner master](../../../PLATFORM-EVENTS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional D1 with failed transport observation and no receiver result; keep failure observation and receiver state unknown.

EV89-04 (NotRun), defined in the [owning master](../../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
