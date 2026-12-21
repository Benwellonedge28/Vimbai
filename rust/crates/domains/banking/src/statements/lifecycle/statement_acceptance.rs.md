<!-- Verify original owner acceptance only; planned design only, no implementation claimed. -->

# Ownership

This file owns Accepted or unresolved read-only stage.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

No second accepted copy on lost response.

# Integration

~~~text
Original import and independent qualified admit receipt
   ↓
Verify original owner acceptance only
   ↓
Authorized administrative or historical monitoring views
~~~

# Scalability

Page scoped native evidence under one immutable covered cut.

# Determinism

Pin original references, native amounts and effective/read versions.

# Resource safety

Retain explicit gaps; no action or disclosure from unqualified state.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry separate observation and durable outcome evidence with exact owner references.

# Testing

**Proposed; NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts.
