# Ownership

This file owns the actuarial verification fixture within Audit `tests/integration`. Planned target `tests/integration/actuarial.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 4008.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Use synthetic, scoped fixture records for actuarial. Declare exact authorized initial state, expected status and independent observed evidence. No live provider, network target, financial write or unapproved action may be part of the fixture.

Assert financial valuation provenance and plan identity independently of equal values when comparing supplied owner results.

# Integration

```text
Accounting, Ledger Services and financial evidence owners
   ↓
actuarial
   ↓
financial assurance review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible actuarial inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

File-specific proposed acceptance (NotRun): Two plans each report USD100 using different scoped IDs; the test rejects exchanged references and records no accounting posting.

Apply [Q](../../AUDIT-ACCEPTANCE-150.md#q) and check the actuarial invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.
