<!-- Available stock by ownership class; planned design only, no implementation claimed. -->

# Ownership

This file owns available stock by ownership class at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Keep three consigned units out of ten owned units available.

# Integration

~~~text
Qualified inventory administrative evidence for stock availability
   ↓
Available stock by ownership class
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock availability records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating available stock by ownership class.

# Resource safety

Keep unauthorized or incomplete rows outside published available stock by ownership class and never mutate source evidence on retry.

# Errors

IncompleteStockAvailabilityEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Keep three consigned units out of ten owned units available. Verify no physical or posting side effects.
