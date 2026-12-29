## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`coverage` and `Support`: evidenced, unverified or unsupported, by requirement. Complete only when every requirement is evidenced, and even then it is evidence of what Vimbai supports, not a finding that books comply.

| Rule | Where it is tested |
| --- | --- |
| Eight of ten requirements is not complete and the two open are named (S03) | `eight_of_ten_requirements_is_not_complete_and_the_two_open_are_named` in `capabilities/coverage_report.rs` |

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
