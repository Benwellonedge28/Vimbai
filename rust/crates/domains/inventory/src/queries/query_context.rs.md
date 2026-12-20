<!-- Query context preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns query context preservation at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Bind permitted warehouse and lot filters before comparing equal totals.

# Integration

~~~text
Qualified inventory administrative evidence for query context
   ↓
Query context preservation
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed query context records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating query context preservation.

# Resource safety

Keep unauthorized or incomplete rows outside published query context preservation and never mutate source evidence on retry.

# Errors

IncompleteQueryContextEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Bind permitted warehouse and lot filters before comparing equal totals. Verify no physical or posting side effects.
