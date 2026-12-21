<!-- Bind exact journey, Book and participant access refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact journey, Book and participant access refs.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Neighbor Book cannot retrieve protected travel metadata

# Integration

~~~text
Book scope and verified participant record
   ↓
Bind exact journey, Book and participant access refs
   ↓
Journey status view
~~~

# Scalability

Page scoped journey context evidence at a fixed cut with configured work limits

# Determinism

Pin journey context identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any journey context metadata; Safe Rust only

# Errors

Absent or incompatible journey context evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed journey context quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Same four-demand context in different Book leaks nothing
