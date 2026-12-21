# Ownership

This file owns the receivable register export contract for Receivables `export`. The planned target `src/export/receivable_register_export.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at pinned source line 2914.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Carry receivable register export with the exact named export record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Separate exact currency and authoritative row identity; equal totals alone are not enough for snapshot equivalence.

# Integration

```text
original source documents, historical records and mapping
   ↓
receivable register export
   ↓
reviewed intake or cutover
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible receivable register export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Swap two debtor links in an otherwise equal-value staging export. Reconciliation flags the association differences even though the total agrees.

Original acceptance context: Apply [J](../../RECEIVABLES-ACCEPTANCE-158.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
