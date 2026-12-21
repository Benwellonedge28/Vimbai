<!-- Maintenance rotable component reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns rotable component reference for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Use durable component identity and trace swaps without duplicating asset positions.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance rotable component reference contract
   ↓
authorized technical, safety oversight or reporting consumer
~~~

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets.

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut.

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation.

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** MA80-10 (NotRun): Record one replacement, then replay old component retirement after response loss. Expected: Keep immutable predecessor link; financial or inventory effects apply once under each owner receipt. MA80-12 (NotRun): Restore two equal-valued assets with switched equipment serial/Book mappings. Expected: Keep import staged and report mismatch; preserve original read history. Module-specific check: rotable component reference evidence preserves source edition and completeness; replay does not authorize a physical action.
