<!-- Scoped delivery observation separate from acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped delivery observation separate from acceptance.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Delivery status cannot invent a warehouse receipt.

# Integration

~~~text
Qualified logistics evidence for delivery evidence
   ↓
Scoped delivery observation separate from acceptance
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped delivery evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing delivery evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing delivery evidence evidence.

# Errors

MissingDeliveryEvidenceEvidence, ScopeMismatch.

# Serialization

Encode scoped delivery observation separate from acceptance with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** An eight-carton custody observation leaves only qualified seven accepted.
