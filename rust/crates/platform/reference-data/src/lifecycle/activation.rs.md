<!-- Lifecycle / activation; planned design only, no implementation claimed. -->

# Ownership

This file owns the activation contract for Reference Data `lifecycle`. The planned target `src/lifecycle/activation.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1370.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated by this companion.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. Switch one reviewed edition into the authorized active slot only after verification and approval; no partial package or stale candidate may become current. This boundary returns scoped reference data or administrative evidence only; aliases do not replace owner identities or change meanings, and a staged edition is not active.

# Integration

~~~text
qualified activated editions and business-time queries
   ↓
Lifecycle / activation
   ↓
reproducible lookup consumers
~~~

# Scalability

No semantic limit is imposed on eligible activation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Switch one reviewed edition into the authorized active slot only after verification and approval; no partial package or stale candidate may become current. The latter must retain prior qualified state and cannot grant authority.
