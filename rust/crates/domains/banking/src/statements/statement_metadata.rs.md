<!-- Gate disclosure of metadata independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Permitted minimal metadata or redacted denial.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Revoked audience cannot see counts, title or timestamps.

# Integration

~~~text
Original reconciled document and current authorization
   ↓
Gate disclosure of metadata independently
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope.
