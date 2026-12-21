<!-- Unresolved issue lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns carry corrective issue refs until verification acknowledged.

# Does not own

This file does not own suppressing open defects or posting.

# Invariants

Completed corrective work with no verification leaves issue unresolved.

# Integration

~~~text
Issue action status and exact verifier receipt
   ↓
Unresolved issue lineage
   ↓
Milestone/closure view
~~~

# Scalability

Page linked issues by project scope.

# Determinism

Pin issue revision and accepted resolution cut.

# Resource safety

No closed label from action completion.

# Errors

IssueVerificationMissing.

# Serialization

Retain action and accepted resolution independently.

# Testing

**Proposed; NotRun.** Two completed actions with no proof remain unresolved.
