<!-- Project qualified leg evidence without overstating journey readiness; planned design only, no implementation claimed. -->

# Ownership

This file owns Project qualified leg evidence without overstating journey readiness.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

One leg's approval not reusable across other destinations

# Integration

~~~text
Qualified vehicle and destination refs
   ↓
Project qualified leg evidence without overstating journey readiness
   ↓
Journey accessibility view
~~~

# Scalability

Page scoped journey leg evidence at a fixed cut with configured work limits

# Determinism

Pin journey leg identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any journey leg metadata; Safe Rust only

# Errors

Absent or incompatible journey leg evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed journey leg quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Second leg missing destination evidence yields unknown
