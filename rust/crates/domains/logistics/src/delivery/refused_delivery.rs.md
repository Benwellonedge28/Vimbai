<!-- Preserve exact refusal proof with original dispatch lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve exact refusal proof with original dispatch lineage.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Refusal not restock or refund

# Integration

~~~text
Qualified recipient refusal and shipment refs
   ↓
Preserve exact refusal proof with original dispatch lineage
   ↓
Delivery outcome summary
~~~

# Scalability

Page scoped refused delivery evidence at a fixed cut with configured work limits

# Determinism

Pin refused delivery identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any refused delivery metadata; Safe Rust only

# Errors

Absent or incompatible refused delivery evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed refused delivery quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Seven accepted and one held remains distinct
