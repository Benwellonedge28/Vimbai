<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `assumptions.rs`, `context.rs`, `effective_date.rs`, `financial_horizon.rs`, `identifiers.rs`, `invariants.rs`, `scope.rs`, `uncertainty.rs`, `validation.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 374.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `assumptions.rs`, `context.rs`, `effective_date.rs`, `financial_horizon.rs`, `identifiers.rs`, `invariants.rs`, `scope.rs`, `uncertainty.rs`, `validation.rs`, `version.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `assumptions.rs`, `context.rs`, `effective_date.rs`, `financial_horizon.rs`, `identifiers.rs`, `invariants.rs`, `scope.rs`, `uncertainty.rs`, `validation.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized Book context and independent financial references
   ↓
Src Foundation composition boundary
   ↓
Finance planning and authorized applications
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Exercise the composition with the verified neighboring interfaces `assumptions.rs`, `context.rs`, `effective_date.rs`, `financial_horizon.rs`, `identifiers.rs`, `invariants.rs`, `scope.rs`, `uncertainty.rs`, `validation.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
