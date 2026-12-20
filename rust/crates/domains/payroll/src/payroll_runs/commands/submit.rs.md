<!-- Exact evidence scope at review submission; planned design only, no implementation claimed. -->

# Ownership

This file owns admit a version-specific candidate for human review.

# Does not own

This file does not own settling or approving run.

# Invariants

An A1 approved input does not support candidate A2 submission even if aggregate is same.

# Integration

~~~text
Draft edition with exact approved sources
   ↓
Exact evidence scope at review submission
   ↓
Payroll review queue
~~~

# Scalability

Check all scoped evidence source refs.

# Determinism

Bind submitted payload and exact candidate revision.

# Resource safety

Do not leak other assignment evidence on failure.

# Errors

InputScopeMismatch.

# Serialization

Persist submission proof with qualified original input types.

# Testing

**Proposed; NotRun.** Swap approved A1 for A2 and verify no submission of false inputs.
