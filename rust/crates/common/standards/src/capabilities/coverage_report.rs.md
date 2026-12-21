<!-- Requirement mapping coverage is not conformance; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped counts of mapped and unresolved requirements.

# Does not own

This file does not own approving conformance or submission.

# Invariants

Only a pinned complete eligible inventory establishes denominator. Missing maps and unassessed entries remain visible and are never labelled conformance approval.

# Integration

~~~text
Qualified source requirements and versioned mapping
   ↓
Requirement mapping coverage is not conformance
   ↓
Assurance coverage readers
~~~

# Scalability

Page unresolved entries in stable order.

# Determinism

Freeze scope and both editions; count distinct requirement IDs.

# Resource safety

Expose only authorized scoped evidence.

# Errors

InventoryUnqualified, MappingAbsent, AssessmentFailed.

# Serialization

Source/mapping editions, outcome counts and scoped references.

# Testing

**Proposed; NotRun.** 8 of 10 qualified maps yields 8 mapped and 2 unresolved without conformance claim.
