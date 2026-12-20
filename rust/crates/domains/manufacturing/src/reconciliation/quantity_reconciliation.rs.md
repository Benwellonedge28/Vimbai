<!-- Compare authorized input and used quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns compare authorized input and used quantities at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Ten issued and eight consumed retain two unused without automatic return.

# Integration

~~~text
Qualified manufacturing administrative evidence for quantity reconciliation
   ↓
Compare authorized input and used quantities
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed quantity reconciliation records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating compare authorized input and used quantities.

# Resource safety

Keep unauthorized or incomplete rows outside published compare authorized input and used quantities and never mutate source evidence on retry.

# Errors

IncompleteQuantityReconciliationEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Ten issued and eight consumed retain two unused without automatic return. Verify no physical or posting side effects.
