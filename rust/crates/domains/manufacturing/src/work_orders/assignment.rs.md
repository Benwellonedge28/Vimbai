<!-- Administrative assignment record; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative assignment record at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Stale prior job approval cannot prove amended assignment.

# Integration

~~~text
Qualified manufacturing administrative evidence for assignment
   ↓
Administrative assignment record
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed assignment records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating administrative assignment record.

# Resource safety

Keep unauthorized or incomplete rows outside published administrative assignment record and never mutate source evidence on retry.

# Errors

IncompleteAssignmentEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Stale prior job approval cannot prove amended assignment. Verify no physical or posting side effects.
