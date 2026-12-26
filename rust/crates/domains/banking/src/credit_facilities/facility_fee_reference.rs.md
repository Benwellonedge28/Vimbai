<!-- Distinguish tariff and actual fee evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Administrative proof reference.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Tariff alone not accounting expense.

# Integration

~~~text
Approved original fee schedule and USD5 observed clause if present
   ↓
Distinguish tariff and actual fee evidence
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

**Proposed; NotRun.** A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting.
