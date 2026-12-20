<!-- Scoped valuation measurement context; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying one proposed measurement's subject, basis and underlying evidence boundary.

# Does not own

This file does not own recognizing ledger amounts or authorizing transfers.

# Invariants

Distinct owners, custodians and subject identities are independent even when amount matches.

# Integration

~~~text
Scoped valuation intent and qualified subject refs
   ↓
Scoped valuation measurement context
   ↓
Measurement gate
~~~

# Scalability

Resolve by exact IDs without broad asset scans.

# Determinism

Pin Book, subject and provenance cut.

# Resource safety

No evidence or identifier disclosure across scope.

# Errors

ScopeMismatch and SubjectUnverified differ.

# Serialization

Store scoped identifiers, valuation purpose and frozen evidence refs.

# Testing

**Proposed; NotRun.** A receipt belonging to the other equal-value asset cannot qualify the requested subject.
