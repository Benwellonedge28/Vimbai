<!-- Retain original journal shape independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Compatible authoritatively qualified labels.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Receipt lookup cannot create recovery or duplicate funds.

# Integration

~~~text
Historical write-off/recovery refs and current permission
   ↓
Retain original journal shape independently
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

**Proposed; NotRun.** USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once.
