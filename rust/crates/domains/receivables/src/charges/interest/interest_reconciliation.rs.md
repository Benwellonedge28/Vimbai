<!-- Pin interest assumptions and approved dated effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Native observed recognized comparison.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

New rates do not backdate automatically.

# Integration

~~~text
Original contract edition and independently computed amount
   ↓
Pin interest assumptions and approved dated effect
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

**Proposed; NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1.
