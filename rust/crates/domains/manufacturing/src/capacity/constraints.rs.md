<!-- Scoped availability constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped availability constraints at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Refuse plan confirmation where underlying authority is stale.

# Integration

~~~text
Qualified manufacturing administrative evidence for constraints
   ↓
Scoped availability constraints
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed constraints records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating scoped availability constraints.

# Resource safety

Keep unauthorized or incomplete rows outside published scoped availability constraints and never mutate source evidence on retry.

# Errors

IncompleteConstraintsEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Refuse plan confirmation where underlying authority is stale. Verify no physical or posting side effects.
