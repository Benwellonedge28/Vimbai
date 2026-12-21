# Ownership

This file owns the archive retrieval contract for Alerts `archival`. The planned target `src/archival/archive_retrieval.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2150.

Exact repository placement verified against pinned master line 2150; planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For archive retrieval, record the retention fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: A retrieval descriptor must retain requested archive edition and digest observation; a listed archive is not content availability.

# Integration

```text
approved rule and allowed evidence projection
   ↓
archive retrieval
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible archive retrieval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Catalog lists record version 2 but no retained content receipt; record known listing and unknown retrieval.

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
