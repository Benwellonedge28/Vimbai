<!-- Stale-aware cargo location view; planned design only, no implementation claimed. -->

# Ownership

This file owns stale-aware cargo location view at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

A stale observation does not become current delivery proof.

# Integration

~~~text
Qualified logistics administrative evidence for cargo location
   ↓
Stale-aware cargo location view
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed cargo location records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating stale-aware cargo location view.

# Resource safety

Keep unauthorized or incomplete rows outside published stale-aware cargo location view and never mutate source evidence on retry.

# Errors

IncompleteCargoLocationEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: A stale observation does not become current delivery proof. Verify no physical or posting side effects.
