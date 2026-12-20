<!-- Src Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named audit module interfaces, including `alerts.rs`, `audit_event.rs`, `audit_writer.rs`, `correlation.rs`, `decision_evidence.rs`, `diagnostics.rs`, `health.rs`, `integrity_binding.rs`, `metrics.rs`, `privacy_filter.rs`, `retention.rs`, `tracing.rs`, `verification.rs`. The pinned owner design declares `src/audit/mod.rs` at line 1964.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Expose the mapped local interfaces: `alerts.rs`, `audit_event.rs`, `audit_writer.rs`, `correlation.rs`, `decision_evidence.rs`, `diagnostics.rs`, `export.rs`, `health.rs`, `integrity_binding.rs`, `metrics.rs`, `privacy_filter.rs`, `retention.rs`, `tracing.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `alerts.rs`, `audit_event.rs`, `audit_writer.rs`, `correlation.rs`, `decision_evidence.rs`, `diagnostics.rs`, `health.rs`, `integrity_binding.rs`, `metrics.rs`, `privacy_filter.rs`, `retention.rs`, `tracing.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Src Audit module boundary
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible audit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Payment confirmed for Book A cannot grant paid service to Book B. A support viewer may see a scoped diagnostic but cannot change the state or export private payment data. In a synthetic composition fixture, import each previously qualified child (`alerts.rs`, `audit_event.rs`, `audit_writer.rs`, `correlation.rs`, `decision_evidence.rs`, `diagnostics.rs`, `health.rs`, `integrity_binding.rs`, `metrics.rs`, `privacy_filter.rs`, `retention.rs`, `tracing.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
