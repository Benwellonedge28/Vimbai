<!-- External Status Mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the external status mapping contract for Alerts `interoperability`. The planned target `src/interoperability/external_status_mapping.rs` is declared in its pinned owner design, line 2387.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For external status mapping, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates.

# Integration

~~~text
valid alert occurrence and authorized recipient mapping
   ↓
External Status Mapping
   ↓
Notifications and scoped external event readers
~~~

# Scalability

No semantic limit is imposed on eligible external status mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The recipient is revoked after alert creation but before handoff, so no protected content is delivered; the alert remains recorded for authorized viewers. In the external status mapping projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
