<!-- Status at named cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns status at named cutoff at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

A delivery update cannot close a hold or imply ordinary goods clearance.

# Integration

~~~text
Qualified inventory administrative evidence for expiry status
   ↓
Status at named cutoff
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed expiry status records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating status at named cutoff.

# Resource safety

Keep unauthorized or incomplete rows outside published status at named cutoff and never mutate source evidence on retry.

# Errors

IncompleteExpiryStatusEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: A delivery update cannot close a hold or imply ordinary goods clearance. Verify no physical or posting side effects.
