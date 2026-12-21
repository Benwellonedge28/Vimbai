<!-- Custody difference indicators; planned design only, no implementation claimed. -->

# Ownership

This file owns custody difference indicators at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Swapped identities fail qualification at unchanged totals.

# Integration

~~~text
Qualified logistics administrative evidence for reconciliation status
   ↓
Custody difference indicators
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed reconciliation status records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating custody difference indicators.

# Resource safety

Keep unauthorized or incomplete rows outside published custody difference indicators and never mutate source evidence on retry.

# Errors

IncompleteReconciliationStatusEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Swapped identities fail qualification at unchanged totals. Verify no physical or posting side effects.
