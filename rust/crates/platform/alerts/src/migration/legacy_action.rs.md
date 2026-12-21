# Ownership

This file owns the legacy action contract for Alerts `migration`. The planned target `src/migration/legacy_action.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2454.

Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 2454; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For legacy action, record the migration fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Legacy alert action metadata retains its original descriptive class and source record reference without treating migration as authorization or execution.

# Integration

```text
approved rule and allowed evidence projection
   ↓
legacy action
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible legacy action work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import synthetic legacy reminder record A1 with unknown category label; preserve source A1 and unresolved mapping, with no action outcome.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
