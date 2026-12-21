<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `aggregation_basis.rs`, `unit_of_account.rs`, `valuation.rs`, `valuation_constraints.rs`, `valuation_context.rs`, `valuation_currency.rs`, `valuation_date.rs`, `valuation_limitations.rs`, `valuation_purpose.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_scope.rs`, `valuation_status.rs`, `valuation_subject.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 415.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. Expose only the mapped local interfaces: `aggregation_basis.rs`, `unit_of_account.rs`, `valuation.rs`, `valuation_constraints.rs`, `valuation_context.rs`, `valuation_currency.rs`, `valuation_date.rs`, `valuation_limitations.rs`, `valuation_purpose.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_scope.rs`, `valuation_status.rs`, `valuation_subject.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `aggregation_basis.rs`, `unit_of_account.rs`, `valuation.rs`, `valuation_constraints.rs`, `valuation_context.rs`, `valuation_currency.rs`, `valuation_date.rs`, `valuation_limitations.rs`, `valuation_purpose.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_scope.rs`, `valuation_status.rs`, `valuation_subject.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
explicit asset identifier and authorized input set
   ↓
Src Foundation composition boundary
   ↓
valuation request qualification
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two assets have the same assessed amount but different custodians and evidence; substitution is rejected. Exercise the composition with the verified neighboring interfaces `aggregation_basis.rs`, `unit_of_account.rs`, `valuation.rs`, `valuation_constraints.rs`, `valuation_context.rs`, `valuation_currency.rs`, `valuation_date.rs`, `valuation_limitations.rs`, `valuation_purpose.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_scope.rs`, `valuation_status.rs`, `valuation_subject.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
