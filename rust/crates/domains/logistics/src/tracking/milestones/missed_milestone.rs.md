<!-- Classify independently evidenced missed item; planned design only, no implementation claimed. -->

# Ownership

This file owns Classify independently evidenced missed item.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Missing sample can't be marked missed

# Integration

~~~text
Qualified explicit failed milestone outcome
   ↓
Classify independently evidenced missed item
   ↓
Tracking history
~~~

# Scalability

Page scoped missed milestone evidence at a fixed cut with configured work limits

# Determinism

Pin missed milestone identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any missed milestone metadata; Safe Rust only

# Errors

Absent or incompatible missed milestone evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed missed milestone quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Partial page cannot turn unseen event into failure
