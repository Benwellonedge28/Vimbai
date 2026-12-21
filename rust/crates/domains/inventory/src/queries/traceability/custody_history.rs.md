<!-- Historical custody chain; planned design only, no implementation claimed. -->

# Ownership

This file owns historical custody chain at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Equal total units cannot conceal exchanged custody identities.

# Integration

~~~text
Qualified inventory administrative evidence for custody history
   ↓
Historical custody chain
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed custody history records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating historical custody chain.

# Resource safety

Keep unauthorized or incomplete rows outside published historical custody chain and never mutate source evidence on retry.

# Errors

IncompleteCustodyHistoryEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Equal total units cannot conceal exchanged custody identities. Verify no physical or posting side effects.
