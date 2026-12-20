<!-- Retain immutable journey plan ordered stop references; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain immutable journey plan ordered stop references.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

New published revision cannot change approved older plan occurrence IDs

# Integration

~~~text
Qualified plan history
   ↓
Retain immutable journey plan ordered stop references
   ↓
Journey review
~~~

# Scalability

Page scoped journey plan evidence at a fixed cut with configured work limits

# Determinism

Pin journey plan identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any journey plan metadata; Safe Rust only

# Errors

Absent or incompatible journey plan evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed journey plan quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** A→B→A separate A occurrences and old B retained
