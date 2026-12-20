<!-- Read activation proof separately from proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns Active plan status only.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

No actual collection or altering unpaid amount.

# Integration

~~~text
Versioned current arrangement and qualified owner receipt
   ↓
Read activation proof separately from proposal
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

**Proposed; NotRun.** A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs.
