<!-- Issued stock history; planned design only, no implementation claimed. -->

# Ownership

This file owns issued stock history at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Count original scoped receipt once after lost reply.

# Integration

~~~text
Qualified inventory administrative evidence for issue history
   ↓
Issued stock history
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed issue history records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating issued stock history.

# Resource safety

Keep unauthorized or incomplete rows outside published issued stock history and never mutate source evidence on retry.

# Errors

IncompleteIssueHistoryEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Count original scoped receipt once after lost reply. Verify no physical or posting side effects.
