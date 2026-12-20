<!-- Carrier evidence projection; planned design only, no implementation claimed. -->

# Ownership

This file owns carrier evidence projection at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

An accepted service request does not generate a carrier status fact.

# Integration

~~~text
Qualified logistics administrative evidence for carrier status
   ↓
Carrier evidence projection
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed carrier status records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating carrier evidence projection.

# Resource safety

Keep unauthorized or incomplete rows outside published carrier evidence projection and never mutate source evidence on retry.

# Errors

IncompleteCarrierStatusEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: An accepted service request does not generate a carrier status fact. Verify no physical or posting side effects.
