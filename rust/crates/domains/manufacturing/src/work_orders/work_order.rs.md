<!-- Work order version and status; planned design only, no implementation claimed. -->

# Ownership

This file owns work order version and status at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Original scope remains traceable after accepted partial completion.

# Integration

~~~text
Qualified manufacturing administrative evidence for work order
   ↓
Work order version and status
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed work order records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating work order version and status.

# Resource safety

Keep unauthorized or incomplete rows outside published work order version and status and never mutate source evidence on retry.

# Errors

IncompleteWorkOrderEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Original scope remains traceable after accepted partial completion. Verify no physical or posting side effects.
