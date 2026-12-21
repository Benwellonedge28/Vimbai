<!-- Keep government account recovery evidence scoped; planned design only, no implementation claimed. -->

# Ownership

This file owns Administrative recovery observation only.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

No collections action or legal assertion.

# Integration

~~~text
Qualified original written-off item and independent later proof
   ↓
Keep government account recovery evidence scoped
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
