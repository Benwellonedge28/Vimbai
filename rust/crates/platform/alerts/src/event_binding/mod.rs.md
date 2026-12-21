# Ownership

This file owns the event binding module surface contract for Alerts `event_binding`. The planned target `src/event_binding/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1327.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1327](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1327).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. Expose the mapped local interfaces: `alert_publication_binding.rs`, `event_checkpoint_binding.rs`, `event_deduplication_binding.rs`, `event_observation_mapping.rs`, `event_provenance_binding.rs`, `event_reconciliation.rs`, `event_replay_binding.rs`, `event_schema_binding.rs`, `event_subscription_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Event-binding facade exposes local descriptor and observation interface families with no event consumption, replay, subscription or publication caused by importing the facade. Direct owner-local child contracts: `alert_publication_binding.rs.md`, `event_checkpoint_binding.rs.md`, `event_deduplication_binding.rs.md`, `event_observation_mapping.rs.md`, `event_provenance_binding.rs.md`, `event_reconciliation.rs.md`, `event_replay_binding.rs.md`, `event_schema_binding.rs.md`, `event_subscription_binding.rs.md`.

# Integration

```text
valid alert occurrence and authorized recipient mapping
   ↓
event binding module surface
   ↓
Notifications and scoped external event readers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible event binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientRevoked`, `TemplateUnsupported`, `DeliveryUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `alert_id`, `recipient_ref`, `template_edition`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A04](../../ALERTS-ACCEPTANCE-169.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock event descriptor S has a subscription reference and a publication report, but no owner handling observation. View reports those references and handling unresolved.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a04`. This is design qualification only; execution and owner acceptance remain NotRun.
