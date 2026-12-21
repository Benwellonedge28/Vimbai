# Ownership

This file owns the forensic engagement verification fixture within Audit `tests/end_to_end`. Planned target `tests/end_to_end/forensic_engagement.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at pinned source line 4058.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Use synthetic, scoped fixture records for forensic engagement. Declare exact authorized initial state, expected status and independent observed evidence. No live provider, network target, financial write or unapproved action may be part of the fixture.

End-to-end accounting review uses inert synthetic records and requires separate evidence, hypothesis, finding review and output publication states.

# Integration

```text
reviewed audit snapshots and underlying receipts
   ↓
forensic engagement
   ↓
reporting and evidence consumers
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible forensic engagement inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Run synthetic duplicate-receipt review with contradiction unresolved. Verify exact evidence linkage and draft report, no accepted finding, external contact or financial mutation.

Original acceptance context: Apply [N](../../AUDIT-ACCEPTANCE-150.md#n) and check the forensic engagement invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
