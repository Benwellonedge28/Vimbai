<!-- Condition segregation; planned design only, no implementation claimed. -->

# Ownership

This file owns condition segregation at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Held recalled lot remains held while unrelated lot stays separately assessed.

# Integration

~~~text
Qualified inventory administrative evidence for stock by condition
   ↓
Condition segregation
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock by condition records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating condition segregation.

# Resource safety

Keep unauthorized or incomplete rows outside published condition segregation and never mutate source evidence on retry.

# Errors

IncompleteStockByConditionEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Held recalled lot remains held while unrelated lot stays separately assessed. Verify no physical or posting side effects.
