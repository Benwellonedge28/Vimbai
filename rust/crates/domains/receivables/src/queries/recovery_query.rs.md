<!-- Apply current privacy scope before history query; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized recovery metadata or denial.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Do not reveal existence after revocation.

# Integration

~~~text
Exact requested original receipt and current access
   ↓
Apply current privacy scope before history query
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

**Proposed; NotRun.** A reviewer loses authorization after a recovery document is queued for view. Prevent both body and existence disclosure; old approval is not reused.
