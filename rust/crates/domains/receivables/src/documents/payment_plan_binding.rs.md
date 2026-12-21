# Ownership

This file owns the payment plan binding contract for Receivables `documents`. The planned target `src/documents/payment_plan_binding.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2143.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. For payment plan binding, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade.

A payment plan document identifies the exact plan revision and its evidence without counting planned instalments as receipts.

# Integration

```text
original source documents, historical records and mapping
   ↓
payment plan binding
   ↓
reviewed intake or cutover
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible payment plan binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Plan V1 references USD20 instalments; a second revision changes schedule but historic V1 remains linked and no applied payment exists.

Apply [J](../../RECEIVABLES-ACCEPTANCE-158.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
