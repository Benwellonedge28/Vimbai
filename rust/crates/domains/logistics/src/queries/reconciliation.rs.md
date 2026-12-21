<!-- Scoped reconciliation read model; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped reconciliation read model at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Equal counts with swapped custodians must show unresolved.

# Integration

~~~text
Qualified logistics administrative evidence for reconciliation
   ↓
Scoped reconciliation read model
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed reconciliation records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating scoped reconciliation read model.

# Resource safety

Keep unauthorized or incomplete rows outside published scoped reconciliation read model and never mutate source evidence on retry.

# Errors

IncompleteReconciliationEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Equal counts with swapped custodians must show unresolved. Verify no physical or posting side effects.
