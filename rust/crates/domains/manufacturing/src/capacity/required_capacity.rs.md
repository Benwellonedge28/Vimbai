<!-- Required versus available records; planned design only, no implementation claimed. -->

# Ownership

This file owns required versus available records at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Require exactly two requested slots while only one currently qualifies.

# Integration

~~~text
Qualified manufacturing administrative evidence for required capacity
   ↓
Required versus available records
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed required capacity records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating required versus available records.

# Resource safety

Keep unauthorized or incomplete rows outside published required versus available records and never mutate source evidence on retry.

# Errors

IncompleteRequiredCapacityEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Require exactly two requested slots while only one currently qualifies. Verify no physical or posting side effects.
