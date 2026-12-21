# Ownership

This file owns the event deduplication binding contract for Alerts `event_binding`. The planned target `src/event_binding/event_deduplication_binding.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1334.

Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 1334; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For event deduplication binding, record the event binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Duplicate-event observations retain original event identity and scope independently from resulting alert occurrence count, not multiplying alerts by repeated observation.

# Integration

```text
valid alert occurrence and authorized recipient mapping
   ↓
event deduplication binding
   ↓
Notifications and scoped external event readers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible event deduplication binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock same office event ID E observed twice, one linked alert occurrence O. Report two observations and one occurrence only, no duplicated records.

Apply [A04](../../ALERTS-ACCEPTANCE-169.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
