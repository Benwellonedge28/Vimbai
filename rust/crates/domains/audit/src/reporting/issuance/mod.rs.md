# Ownership

This file owns the reporting / issuance module surface contract within Audit `reporting/issuance`. Planned target `src/reporting/issuance/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 2692.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Expose only the mapped child interfaces from this root: `report_approval.rs`, `report_issuance.rs`, `report_review.rs`, `report_revision.rs`, `report_signature_reference.rs`, `report_withdrawal.rs`. Importing them does not create an engagement or grant authority.

# Integration

```text
reviewed audit snapshots and underlying receipts
   ↓
reporting / issuance module surface
   ↓
reporting and evidence consumers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible reporting / issuance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [N](../../../AUDIT-ACCEPTANCE-150.md#n) and check the reporting / issuance module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2692) declares this planned path. Nothing here asserts implemented behavior. Extend [N](../../../AUDIT-ACCEPTANCE-150.md#n) using only scoped synthetic fixtures:

Freeze edition E on snapshot S. Subsequent record appears in E2 only, E bytes remain unchanged, and receipt-free delivery stays SentUnconfirmed.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
