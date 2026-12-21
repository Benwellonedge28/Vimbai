<!-- Scoped shift reference reader; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped shift reference reader at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

A published shift does not establish a qualified booking.

# Integration

~~~text
Qualified manufacturing administrative evidence for shifts
   ↓
Scoped shift reference reader
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed shifts records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating scoped shift reference reader.

# Resource safety

Keep unauthorized or incomplete rows outside published scoped shift reference reader and never mutate source evidence on retry.

# Errors

IncompleteShiftsEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: A published shift does not establish a qualified booking. Verify no physical or posting side effects.
