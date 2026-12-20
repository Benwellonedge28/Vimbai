<!-- Webhooks attempt validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the attempt validation contract for Webhooks `delivery/attempts`. The planned target `src/delivery/attempts/attempt_validation.rs` appears in the pinned master at source line 1112.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Transport response, receiver processing and business effects are separate facts. Only matching receiver-side evidence can confirm its handling. For attempt validation, record the delivery / attempts fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
durable event and scoped delivery intent
   ↓
Webhooks attempt validation
   ↓
delivery outcome reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible attempt validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransportUnknown`, `ReceiverUnconfirmed`, `SequenceBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `delivery_id`, `attempt_id`, `recipient_scope`, `transport_status`, `receiver_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A successful HTTP response arrives but no receiver processing receipt. Report transport accepted, not processed or posted. Separately verify this attempt validation read model reports unavailable rather than making an unqualified owner result appear complete.
