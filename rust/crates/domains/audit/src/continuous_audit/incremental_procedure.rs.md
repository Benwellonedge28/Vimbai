<!-- Incremental Procedure evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental procedure contract within Audit `continuous_audit`. Planned target `src/continuous_audit/incremental_procedure.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 2806. The pinned owner design declares `src/continuous_audit/incremental_procedure.rs` at line 2806.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Keep the incremental procedure value attached to the qualified continuous audit work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
reviewed audit snapshots and underlying receipts
   ↓
Incremental Procedure evidence boundary
   ↓
reporting and evidence consumers
~~~

# Scalability

No semantic limit is imposed on eligible incremental procedure inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** **NotRun.** Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot. At the incremental procedure boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Keep the incremental procedure value attached to the qualified continuous audit work record; presence alone does not cover another scope, assertion, period or status. Compare the independent source result, not an inferred write.
