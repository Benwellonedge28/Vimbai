<!-- Missing-item exception list; planned design only, no implementation claimed. -->

# Ownership

This file owns missing-item exception list at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

An open case remains distinct from return receipt and refund.

# Integration

~~~text
Qualified logistics administrative evidence for exceptions
   ↓
Missing-item exception list
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed exceptions records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating missing-item exception list.

# Resource safety

Keep unauthorized or incomplete rows outside published missing-item exception list and never mutate source evidence on retry.

# Errors

IncompleteExceptionsEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: An open case remains distinct from return receipt and refund. Verify no physical or posting side effects.
