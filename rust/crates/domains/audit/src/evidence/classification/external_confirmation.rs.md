<!-- Requested versus answered confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying separately attributable confirmation request and observed response evidence.

# Does not own

This file does not own contacting outside parties or drawing an adverse inference.

# Invariants

An unanswered confirmation does not prove a financial outcome or wrongdoing. Retain request and response status separately.

# Integration

~~~text
Approved inert confirmation record and owner evidence
   ↓
Requested versus answered confirmation
   ↓
Audit assertion qualification
~~~

# Scalability

Page records by entity and scoped engagement.

# Determinism

Pin correlation ID and cutoff.

# Resource safety

Do not dispatch follow-ups or expose unqualified names in summaries.

# Errors

Unanswered, WrongRespondent and QualifiedResponse differ.

# Serialization

Record request, optional qualified response and independent review state.

# Testing

**Proposed; NotRun.** A request with no reply yields unanswered, not a financial or fraud conclusion.
