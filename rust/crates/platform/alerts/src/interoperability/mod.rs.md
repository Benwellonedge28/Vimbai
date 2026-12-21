<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `event_schema_binding.rs`, `external_status_mapping.rs`, `interchange_validation.rs`, `interoperability_receipt.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2383.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. Expose the mapped local interfaces: `event_schema_binding.rs`, `external_alert_contract.rs`, `external_incident_reference.rs`, `external_rule_mapping.rs`, `external_severity_mapping.rs`, `external_status_mapping.rs`, `interchange_validation.rs`, `interoperability_receipt.rs`, `telemetry_signal_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects. Expose each previously verified child interface only in its declared role: `event_schema_binding.rs`, `external_status_mapping.rs`, `interchange_validation.rs`, `interoperability_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
valid alert occurrence and authorized recipient mapping
   ↓
Src Interoperability module boundary
   ↓
Notifications and scoped external event readers
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The recipient is revoked after alert creation but before handoff, so no protected content is delivered; the alert remains recorded for authorized viewers. In a synthetic composition fixture, import each previously qualified child (`event_schema_binding.rs`, `external_status_mapping.rs`, `interchange_validation.rs`, `interoperability_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
