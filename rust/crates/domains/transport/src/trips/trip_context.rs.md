<!-- Map exact read context to operator and Book proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Map exact read context to operator and Book proof.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Profile selection doesn't issue qualified operator rights

# Integration

~~~text
Book scope and external rights observation
   ↓
Map exact read context to operator and Book proof
   ↓
Trip status reader
~~~

# Scalability

Page scoped trip context evidence at a fixed cut with configured work limits

# Determinism

Pin trip context identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any trip context metadata; Safe Rust only

# Errors

Absent or incompatible trip context evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed trip context quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Expired operational claim still blocked in entitled Book
