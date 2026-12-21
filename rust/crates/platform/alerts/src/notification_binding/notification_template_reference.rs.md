<!-- Notification Template Reference scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the notification template reference contract for Alerts `notification_binding`. The pinned owner design declares `src/notification_binding/notification_template_reference.rs` at line 1389.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For notification template reference, record the notification binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
valid alert occurrence and authorized recipient mapping
   ↓
Notification Template Reference scoped contract
   ↓
Notifications and scoped external event readers
~~~

# Scalability

No semantic limit is imposed on eligible notification template reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The recipient is revoked after alert creation but before handoff, so no protected content is delivered; the alert remains recorded for authorized viewers. File-specific observation to verify: For notification template reference, record the notification binding fact with effective scope and source edition. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
