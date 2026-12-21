# Ownership

This file owns the regulatory change signal contract for Alerts `compliance_binding`. The planned target `src/compliance_binding/regulatory_change_signal.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1536.

Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 1536; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For regulatory change signal, record the compliance binding fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An external regulatory-change observation carries original source edition and effective date separately from independently verified applicability to an organisation; no legal interpretation.

# Integration

```text
approved rule and allowed evidence projection
   ↓
regulatory change signal
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible regulatory change signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock source update R edition2 reported but organisation applicability absent. Display source update as information only, applicability unresolved and no mandatory alert action.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
