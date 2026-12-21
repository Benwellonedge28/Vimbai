<!-- Src Integration Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src integration liabilities module surface and declared child composition, including `contractual_interest.rs`, `debt_position.rs`. The pinned owner design declares `src/integration/liabilities/mod.rs` at line 1540.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `contractual_interest.rs`, `debt_position.rs`, `repayment_schedule.rs`, `repayment_terms.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `contractual_interest.rs`, `debt_position.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized Book context and independent financial references
   ↓
Src Integration Liabilities composition boundary
   ↓
Finance planning and authorized applications
~~~

# Scalability

No semantic limit is imposed on eligible integration / liabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Exercise the composition with the verified neighboring interfaces `contractual_interest.rs`, `debt_position.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
