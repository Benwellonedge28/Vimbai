<!-- Integrations document verification binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the document verification binding contract for Integrations `integration/documents`. The planned target `src/integration/documents/document_verification_binding.rs` appears in the pinned master at source line 2396.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Separate durable local staging, external transport, provider processing and owner effect. Only separately confirmed Banking, ledger or domain results may upgrade the business state. For document verification binding, record the integration / documents fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
qualified application request and provider/owner evidence
   ↓
Integrations document verification binding
   ↓
scoped reconciliation and authorized read consumers
~~~

# Scalability

No semantic limit is imposed on eligible document verification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `ConflictingReference`, `EffectUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_evidence_ref`, `external_reference`, `owner_effect_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A provider acknowledges a bank file; no Banking statement evidence arrives. Mark transfer accepted, no receipt allocation or ledger posting; reconcile only original operation. Separately verify this document verification binding read model reports unavailable rather than making an unqualified owner result appear complete.
