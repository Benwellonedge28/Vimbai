<!-- Api-Server operation observation; planned design only, no implementation claimed. -->

# Ownership

This file owns the operation observation contract for Api Server `observability`. The planned target `src/observability/operation_observation.rs` appears in the pinned master at source line 4049.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For operation observation, validate the applicable observability interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
authorized operational intent and independently observed evidence
   ↓
Api-Server operation observation
   ↓
scoped monitoring and administrative projections
~~~

# Scalability

No semantic limit is imposed on eligible operation observation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A three-item administrative batch has one applied, one denied and one unknown after interruption. Return individual statuses, not a blanket success. Separately verify this operation observation read model reports unavailable rather than making an unqualified owner result appear complete.
