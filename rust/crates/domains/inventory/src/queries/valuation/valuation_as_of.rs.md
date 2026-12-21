<!-- Valuation comparison by exact cut; planned design only, no implementation claimed. -->

# Ownership

This file owns valuation comparison by exact cut at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Historical issue basis does not inherit current USD4 pricing.

# Integration

~~~text
Qualified inventory administrative evidence for valuation as of
   ↓
Valuation comparison by exact cut
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed valuation as of records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating valuation comparison by exact cut.

# Resource safety

Keep unauthorized or incomplete rows outside published valuation comparison by exact cut and never mutate source evidence on retry.

# Errors

IncompleteValuationAsOfEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Historical issue basis does not inherit current USD4 pricing. Verify no physical or posting side effects.
