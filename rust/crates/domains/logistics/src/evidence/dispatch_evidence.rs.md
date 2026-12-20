<!-- Dispatch provenance independent from billable quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns dispatch provenance independent from billable quantity.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not use dispatch quantity absent approved charge basis.

# Integration

~~~text
Qualified logistics evidence for dispatch evidence
   ↓
Dispatch provenance independent from billable quantity
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped dispatch evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing dispatch evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing dispatch evidence evidence.

# Errors

MissingDispatchEvidenceEvidence, ScopeMismatch.

# Serialization

Encode dispatch provenance independent from billable quantity with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Ten dispatched cannot justify USD20 when only seven accepted at USD2.
