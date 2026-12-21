<!-- Movement timeline; planned design only, no implementation claimed. -->

# Ownership

This file owns movement timeline at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Keep moved and merely proposed movements on distinct timeline tracks.

# Integration

~~~text
Qualified inventory administrative evidence for movement history
   ↓
Movement timeline
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed movement history records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating movement timeline.

# Resource safety

Keep unauthorized or incomplete rows outside published movement timeline and never mutate source evidence on retry.

# Errors

IncompleteMovementHistoryEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Keep moved and merely proposed movements on distinct timeline tracks. Verify no physical or posting side effects.
