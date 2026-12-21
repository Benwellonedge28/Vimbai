<!-- Planning shortage signals; planned design only, no implementation claimed. -->

# Ownership

This file owns planning shortage signals at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Flag competing requests without effect on equipment or roster.

# Integration

~~~text
Qualified manufacturing administrative evidence for bottlenecks
   ↓
Planning shortage signals
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed bottlenecks records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating planning shortage signals.

# Resource safety

Keep unauthorized or incomplete rows outside published planning shortage signals and never mutate source evidence on retry.

# Errors

IncompleteBottlenecksEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Flag competing requests without effect on equipment or roster. Verify no physical or posting side effects.
