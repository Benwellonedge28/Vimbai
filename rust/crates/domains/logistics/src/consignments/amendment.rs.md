<!-- Versioned administrative consignment amendment; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned administrative consignment amendment.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not rewrite the prior carrier request after scope change.

# Integration

~~~text
Qualified logistics evidence for amendment
   ↓
Versioned administrative consignment amendment
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped amendment references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing amendment and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing amendment evidence.

# Errors

MissingAmendmentEvidence, ScopeMismatch.

# Serialization

Encode versioned administrative consignment amendment with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Change service need, retain original request and no implied trip.
