<!-- Owner-keyed stock balances; planned design only, no implementation claimed. -->

# Ownership

This file owns owner-keyed stock balances at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Separate owned and consigned balances without making either an entitlement.

# Integration

~~~text
Qualified inventory administrative evidence for stock by owner
   ↓
Owner-keyed stock balances
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock by owner records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating owner-keyed stock balances.

# Resource safety

Keep unauthorized or incomplete rows outside published owner-keyed stock balances and never mutate source evidence on retry.

# Errors

IncompleteStockByOwnerEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Separate owned and consigned balances without making either an entitlement. Verify no physical or posting side effects.
