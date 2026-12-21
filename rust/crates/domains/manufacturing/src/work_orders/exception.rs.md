<!-- Work exception evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns work exception evidence at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Administrative resolution alone keeps units on quality hold.

# Integration

~~~text
Qualified manufacturing administrative evidence for exception
   ↓
Work exception evidence
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed exception records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating work exception evidence.

# Resource safety

Keep unauthorized or incomplete rows outside published work exception evidence and never mutate source evidence on retry.

# Errors

IncompleteExceptionEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Administrative resolution alone keeps units on quality hold. Verify no physical or posting side effects.
