<!-- Event binding / event observation mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the event observation mapping contract for Alerts `event_binding`. The planned target `src/event_binding/event_observation_mapping.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1329.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For event observation mapping, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
valid alert occurrence and authorized recipient mapping
   ↓
Event binding / event observation mapping
   ↓
Notifications and scoped external event readers
~~~

# Scalability

No semantic limit is imposed on eligible event observation mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/event_binding/event_observation_mapping.rs, use an isolated fixture for this contract: For event observation mapping, preserve raw reference, source unit, schema edition and row outcome. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
