<!-- Webhooks correlation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the correlation binding contract for Webhooks `envelopes/metadata`. The planned target `src/envelopes/metadata/correlation_binding.rs` appears in the pinned master at source line 723.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Keep immutable source ID, scope and version. Use approved integrity and authentication library interfaces only, with restricted payload projection; validation does not make receiver processing true. For correlation binding, record the envelopes / metadata fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
qualified source event and permitted recipient projection
   ↓
Webhooks correlation binding
   ↓
approved transport boundary
~~~

# Scalability

No semantic limit is imposed on eligible correlation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EnvelopeInvalid`, `SchemaUnsupported`, `ProjectionDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `envelope_version`, `recipient_scope`, `payload_edition`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One permitted event includes internal metadata outside the approved projection. Serialize only approved fields and keep immutable original event reference. Separately verify this correlation binding read model reports unavailable rather than making an unqualified owner result appear complete.
