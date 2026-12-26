<!-- Interruption evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interruption fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/long_running/interruption.rs` at line 485.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Classify boundary as before submit, issued, or evidence persisted; reclaim local handles without discarding unanswered submissions.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Interruption evidence contract
   ↓
The scoped evidence consumer and proposed regression harness
~~~

# Scalability

Use provisioned processing budgets; show unfinished coverage rather than changing a prior qualified record.

# Determinism

Freeze the scoped observation and owner version before comparing; stable identifiers distinguish original and later evidence.

# Resource safety

Use bounded safe Rust fixtures with isolated in-process resources and no live provider calls.

# Errors

Distinguish unsupported input, incomplete coverage, conflicting result and unavailable source evidence.

# Serialization

Keep stable record identity, scope, observed edition and explicit outcome separate; unknown does not encode success.

# Testing

**Proposed; NotRun.** After two of five observed checkpoints, the mock provider becomes unavailable. Preserve the qualified two and an unresolved continuation; do not call the suffix failed or complete.
