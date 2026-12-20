<!-- Energy evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the energy fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/budgets/energy.rs` at line 657.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Distinguish predicted joules, observed joules and unknown reading; stop admission for nonessential work when policy warrants.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Energy evidence contract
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

**Proposed; NotRun.** Mock power ledger has known allowance and unavailable current draw; remaining budget is unknown, not maximum allowance or true exhausted.
