<!-- Expose unresolved matching/evidence gaps; planned design only, no implementation claimed. -->

# Ownership

This file owns Coverage status view.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Cannot certify release or completion from partial.

# Integration

~~~text
Qualified checks plus partial cursor proof
   ↓
Expose unresolved matching/evidence gaps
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

**Proposed; NotRun.** Read 501 scoped fixture rows in pages with bounded resource use and exact matching coverage; cancellation reports partial rather than complete.
