<!-- Evidence Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the evidence binding contract for Finance `security`. The pinned owner design declares `src/security/evidence_binding.rs` at line 1834.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A placeholder, estimate, measured zero and missing result have distinct tags. No result event authorizes an effect or expands disclosure rights. For evidence binding, retain accepted basis, ordered evidence and quality outcome. Empty input, verified zero, stale data and never-run processing cannot share a result status.

# Integration

~~~text
authorized measurements, state change evidence and display rules
   ↓
Evidence Binding
   ↓
scoped monitoring and authorized next-step review
~~~

# Scalability

No semantic limit is imposed on eligible evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnqualified`, `DisclosureDenied`, `EditionSuperseded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observed_at`, `meaning_kind`, `basis_edition`, `access_ref`, `original_event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view. For the evidence binding boundary, assert the named invariant without changing owner state; record missing coverage separately.
