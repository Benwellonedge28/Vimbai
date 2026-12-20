<!-- Src Reconciliation Resolution module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resolution module interfaces, including `manual_review_binding.rs`, `resolution_evidence.rs`. The pinned owner design declares `src/reconciliation/resolution/mod.rs` at line 1459.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. Expose the mapped local interfaces: `authoritative_domain_binding.rs`, `manual_review_binding.rs`, `resolution_evidence.rs`, `resolution_request.rs`. Importing does not call a provider, dispatch delivery or apply effects. Expose each previously verified child interface only in its declared role: `manual_review_binding.rs`, `resolution_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified application request and provider/owner evidence
   ↓
Src Reconciliation Resolution module boundary
   ↓
scoped reconciliation and authorized read consumers
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A provider acknowledges a bank file; no Banking statement evidence arrives. Mark transfer accepted, no receipt allocation or ledger posting; reconcile only original operation. In a synthetic composition fixture, import each previously qualified child (`manual_review_binding.rs`, `resolution_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
