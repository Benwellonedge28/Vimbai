<!-- Accepted physical stock; planned design only, no implementation claimed. -->

# Ownership

This file owns accepted physical stock at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Count seven accepted rather than nine dispatched.

# Integration

~~~text
Qualified inventory administrative evidence for stock on hand
   ↓
Accepted physical stock
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock on hand records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating accepted physical stock.

# Resource safety

Keep unauthorized or incomplete rows outside published accepted physical stock and never mutate source evidence on retry.

# Errors

IncompleteStockOnHandEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Count seven accepted rather than nine dispatched. Verify no physical or posting side effects.
