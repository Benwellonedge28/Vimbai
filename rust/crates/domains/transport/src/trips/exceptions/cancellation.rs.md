<!-- Keep cancellation evidence with exact effective scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep cancellation evidence with exact effective scope.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Future cancellation cannot remove completed records

# Integration

~~~text
Qualified cancellation and owner outcome refs
   ↓
Keep cancellation evidence with exact effective scope
   ↓
Trip audit
~~~

# Scalability

Page scoped cancellation evidence at a fixed cut with configured work limits

# Determinism

Pin cancellation identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any cancellation metadata; Safe Rust only

# Errors

Absent or incompatible cancellation evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed cancellation quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Historical deliveries remain after future leg canceled
