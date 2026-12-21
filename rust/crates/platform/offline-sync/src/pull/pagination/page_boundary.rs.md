<!-- Page boundary evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the page boundary fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/pull/pagination/page_boundary.rs` at line 1056.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Capture start/end and source sequence; verify no duplicate or unqualified skip between adjacent pages.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Page boundary evidence contract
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

**Proposed; NotRun.** Read two of five local records and preserve exact boundary; a later scope's first item must not replace the next eligible original item.
