<!-- Immutable batch history; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable batch history at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Unrelated same-product batch does not inherit a different batch identity.

# Integration

~~~text
Qualified inventory administrative evidence for batch history
   ↓
Immutable batch history
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed batch history records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating immutable batch history.

# Resource safety

Keep unauthorized or incomplete rows outside published immutable batch history and never mutate source evidence on retry.

# Errors

IncompleteBatchHistoryEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Unrelated same-product batch does not inherit a different batch identity. Verify no physical or posting side effects.
