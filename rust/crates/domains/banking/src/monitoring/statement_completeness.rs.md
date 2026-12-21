<!-- Require covered statement population; planned design only, no implementation claimed. -->

# Ownership

This file owns Complete or partial at same cut.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Last page missing must not show complete.

# Integration

~~~text
Expected scope and verified cursor exhaustion
   ↓
Require covered statement population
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
