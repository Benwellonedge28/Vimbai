<!-- Line-level scope for accepted quantities and charge references; planned design only, no implementation claimed. -->

# Ownership

This file owns line-level scope for accepted quantities and charge references.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Dispatched quantity cannot silently substitute for accepted charge basis.

# Integration

~~~text
Qualified logistics evidence for consignment line
   ↓
Line-level scope for accepted quantities and charge references
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped consignment line references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing consignment line and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing consignment line evidence.

# Errors

MissingConsignmentLineEvidence, ScopeMismatch.

# Serialization

Encode line-level scope for accepted quantities and charge references with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Qualified rate USD2 at seven accepted yields candidate USD14.
