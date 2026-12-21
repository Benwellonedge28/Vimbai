# Ownership

This file owns the modes → effectively once binding boundary in Events delivery. Its planned source is listed in the [owning master](../../../PLATFORM-EVENTS-DESIGN.md) at 2187ba166dcc; it is not implemented there.

Exact repository placement verified against [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) line 1118 for `rust/crates/platform/events/src/delivery/modes/effectively_once_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own consumer business logic, ledger commit, external financial settlement, access policy or Runtime scheduling mechanics.

# Invariants

Require atomic receipt/effect deduplication at consumer or an authoritative idempotent owner; unsupported sinks remain at-least-once attempts.

Reconciliation rule: Binding metadata cites declared effectively-once mode and independent owner evidence reference, not a guarantee from transport labels. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
Scoped published event and subscription revision
   ↓
events/delivery/modes/effectively_once_binding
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

File-specific proposed acceptance (NotRun): D1 effectively-once label has no owner result, D2 same label has receipt ref R2; record differing evidence coverage without inferring posting.

Case trace: [PLATFORM-EVENTS-DESIGN.md](../../../PLATFORM-EVENTS-DESIGN.md) / EV89-04.

EV89-04 (NotRun), defined in the [owning master](../../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.
