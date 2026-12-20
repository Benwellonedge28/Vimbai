<!-- Read projection replay; planned design only, no implementation claimed. -->

# Ownership

This file owns read projection replay at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Rebuild of one accepted seven-unit receipt is additive once only.

# Integration

~~~text
Qualified logistics administrative evidence for rebuild
   ↓
Read projection replay
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed rebuild records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating read projection replay.

# Resource safety

Keep unauthorized or incomplete rows outside published read projection replay and never mutate source evidence on retry.

# Errors

IncompleteRebuildEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Rebuild of one accepted seven-unit receipt is additive once only. Verify no physical or posting side effects.
