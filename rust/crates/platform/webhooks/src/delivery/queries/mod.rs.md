<!-- Src Delivery Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `delivery_history.rs`, `delivery_summary.rs`. The pinned owner design declares `src/delivery/queries/mod.rs` at line 1134.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. Expose the mapped local interfaces: `delivery_history.rs`, `delivery_listing.rs`, `delivery_lookup.rs`, `delivery_summary.rs`. Importing does not call a provider, dispatch delivery or apply effects. Expose each previously verified child interface only in its declared role: `delivery_history.rs`, `delivery_summary.rs`. Importing the group dispatches no work.

# Integration

~~~text
durable event and scoped delivery intent
   ↓
Src Delivery Queries module boundary
   ↓
delivery outcome reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible delivery / queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A successful HTTP response arrives but no receiver processing receipt. Report transport accepted, not processed or posted. In a synthetic composition fixture, import each previously qualified child (`delivery_history.rs`, `delivery_summary.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
