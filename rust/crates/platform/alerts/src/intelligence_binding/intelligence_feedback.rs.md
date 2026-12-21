# Ownership

This file owns the intelligence feedback contract for Alerts `intelligence_binding`. The planned target `src/intelligence_binding/intelligence_feedback.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1510.


Exact planned placement: [pinned master](../../ALERTS-DESIGN.md) at source line 1510; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For intelligence feedback, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

Reconciliation rule: A reviewer annotation is an independent record linked to its prediction edition and does not overwrite original prediction or observed outcome.

# Integration

```text
approved rule and allowed evidence projection
   ↓
intelligence feedback
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible intelligence feedback work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Reviewer marks prediction P1 irrelevant for office activity. Show that annotation and preserve P1 exactly; no outcome becomes completed.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
