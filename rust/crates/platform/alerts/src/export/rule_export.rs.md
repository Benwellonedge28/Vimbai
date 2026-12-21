# Ownership

This file owns the rule export contract for Alerts `export`. The planned target `src/export/rule_export.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2364.

Exact repository placement verified against [pinned master](../../ALERTS-DESIGN.md) line 2364 for `rust/crates/platform/alerts/src/export/rule_export.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For rule export, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates.

Reconciliation rule: Rule export metadata describes definition identity and edition independently of alert occurrence, generation and action.

# Integration

```text
approved rule and allowed evidence projection
   ↓
rule export
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible rule export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Rules R1/v1 and R1/v2 share title but remain separate snapshot references; neither has occurrence or delivery evidence.

Case trace: [a05](../../ALERTS-ACCEPTANCE-169.md#a05).

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
