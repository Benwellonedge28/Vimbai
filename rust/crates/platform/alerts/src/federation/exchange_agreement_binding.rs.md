# Ownership

This file owns the exchange agreement binding contract for Alerts `federation`. The planned target `src/federation/exchange_agreement_binding.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1765.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1765](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1765).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Events carry immutable occurrence and intended-recipient scope. Notifications owns delivery; Alerts cannot infer recipient read or business resolution from provider receipt. For exchange agreement binding, record the federation fact with effective scope and source edition. A request or transport result cannot advance independent business state.

**File-specific invariant:** Federation agreement catalogue records agreement reference, scope and edition separately from independently observed exchange eligibility and outcome. Missing current result leaves exchange blocked.

# Integration

```text
valid alert occurrence and authorized recipient mapping
   ↓
exchange agreement binding
   ↓
Notifications and scoped external event readers
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible exchange agreement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture agreement A edition 2 has prior scope result for edition 1 only. Report stale/unqualified and no exchange.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a04`. This is design qualification only; execution and owner acceptance remain NotRun.
