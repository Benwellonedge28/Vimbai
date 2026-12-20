<!-- Api-Server configuration binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the configuration binding contract for Api Server `administration`. The planned target `src/administration/configuration_binding.rs` appears in the pinned master at source line 4112.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For configuration binding, use the approved route and operation registry; no caller-supplied destinations or arbitrary payload execution. Registered state is not actual readiness.

# Integration

~~~text
authorized operational intent and independently observed evidence
   ↓
Api-Server configuration binding
   ↓
scoped monitoring and administrative projections
~~~

# Scalability

No semantic limit is imposed on eligible configuration binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A three-item administrative batch has one applied, one denied and one unknown after interruption. Return individual statuses, not a blanket success. Separately verify this configuration binding read model reports unavailable rather than making an unqualified owner result appear complete.
