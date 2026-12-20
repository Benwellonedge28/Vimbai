<!-- Forensic Report; planned design only, no implementation claimed. -->

# Ownership

This file owns the forensic report contract within Audit `reporting/types`. Planned target `src/reporting/types/forensic_report.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 2685. The planned target `src/reporting/types/forensic_report.rs` is declared in its pinned owner design, line 2685.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Keep the forensic report value attached to the qualified reporting / types work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
reviewed audit snapshots and underlying receipts
   ↓
Forensic Report
   ↓
reporting and evidence consumers
~~~

# Scalability

No semantic limit is imposed on eligible forensic report inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot. In the forensic report projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
