<!-- Webhooks payload retention binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the payload retention binding contract for Webhooks `retention`. The planned target `src/retention/payload_retention_binding.rs` appears in the pinned master at source line 1654.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. For payload retention binding, record the retention fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
sanitized operational data and bounded queue state
   ↓
Webhooks payload retention binding
   ↓
webhook operators and verification consumers
~~~

# Scalability

No semantic limit is imposed on eligible payload retention binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fill one tenant queue with synthetic messages. Record a scoped pressure outcome without erasing durable records or blocking another tenant; do not contact live recipients. Separately verify this payload retention binding read model reports unavailable rather than making an unqualified owner result appear complete.
