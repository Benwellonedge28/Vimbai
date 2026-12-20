<!-- Historical stock projection; planned design only, no implementation claimed. -->

# Ownership

This file owns historical stock projection at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Return original cut unchanged after late approved variance adjustment.

# Integration

~~~text
Qualified inventory administrative evidence for stock as of
   ↓
Historical stock projection
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock as of records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating historical stock projection.

# Resource safety

Keep unauthorized or incomplete rows outside published historical stock projection and never mutate source evidence on retry.

# Errors

IncompleteStockAsOfEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Return original cut unchanged after late approved variance adjustment. Verify no physical or posting side effects.
