# Ownership

This file owns the telemetry signal binding contract for Alerts `interoperability`. The planned target `src/interoperability/telemetry_signal_binding.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2390.

Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 2390; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For telemetry signal binding, record the interoperability fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Telemetry signal observation metadata preserves source units and observed cutoff while keeping estimated or advisory status separate from confirmed owner findings.

# Integration

```text
valid alert occurrence and authorized recipient mapping
   ↓
telemetry signal binding
   ↓
Notifications and scoped external event readers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible telemetry signal binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock office service reports two pending tasks at cutoff W; next observation unavailable. Show observed2 at W and current unknown, no action.

Apply [A04](../../ALERTS-ACCEPTANCE-169.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
