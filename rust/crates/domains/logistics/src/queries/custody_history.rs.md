<!-- Custodian lineage query; planned design only, no implementation claimed. -->

# Ownership

This file owns custodian lineage query at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Returned replay receipt preserves exact original custodian.

# Integration

~~~text
Qualified logistics administrative evidence for custody history
   ↓
Custodian lineage query
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed custody history records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating custodian lineage query.

# Resource safety

Keep unauthorized or incomplete rows outside published custodian lineage query and never mutate source evidence on retry.

# Errors

IncompleteCustodyHistoryEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Returned replay receipt preserves exact original custodian. Verify no physical or posting side effects.
