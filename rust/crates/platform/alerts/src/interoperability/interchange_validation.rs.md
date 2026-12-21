<!-- Interchange Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the interchange validation contract for Alerts `interoperability`. The pinned owner design declares `src/interoperability/interchange_validation.rs` at line 2391.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For interchange validation, record the interoperability fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
valid alert occurrence and authorized recipient mapping
   ↓
Interchange Validation
   ↓
Notifications and scoped external event readers
~~~

# Scalability

No semantic limit is imposed on eligible interchange validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The recipient is revoked after alert creation but before handoff, so no protected content is delivered; the alert remains recorded for authorized viewers. For the interchange validation boundary, assert the named invariant without changing owner state; record missing coverage separately.
