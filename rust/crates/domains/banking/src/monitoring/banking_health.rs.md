<!-- Show complete coverage only with independent checks; planned design only, no implementation claimed. -->

# Ownership

This file owns Health evidence or partial.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

No normal/zero fallback if final source is missing.

# Integration

~~~text
Expected scope, last qualified owner witness and coverage
   ↓
Show complete coverage only with independent checks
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
