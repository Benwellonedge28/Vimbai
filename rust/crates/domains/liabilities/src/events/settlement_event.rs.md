<!-- Match observation to bounded component allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns match observation to bounded component allocation for SettlementRef, currency and original OpId.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No automatic discharge or payment execution

# Integration

~~~text
Scoped SettlementRef, currency and original OpId
   ↓
Match observation to bounded component allocation
   ↓
Authorized settlement event review
~~~

# Scalability

Page scoped settlement event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous settlement event unchanged.

# Serialization

Versioned scope, SettlementRef, currency and original OpId, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Principal 800 charges 30 after independently approved split.
