<!-- Stable query continuation; planned design only, no implementation claimed. -->

# Ownership

This file owns stable query continuation at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Reject a cursor resumed against a different warehouse scope or cut.

# Integration

~~~text
Qualified inventory administrative evidence for pagination binding
   ↓
Stable query continuation
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed pagination binding records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating stable query continuation.

# Resource safety

Keep unauthorized or incomplete rows outside published stable query continuation and never mutate source evidence on retry.

# Errors

IncompletePaginationBindingEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Reject a cursor resumed against a different warehouse scope or cut. Verify no physical or posting side effects.
