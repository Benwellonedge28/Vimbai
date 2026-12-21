# Ownership

This file owns the financial statement reference contract for Analytics `accounting_integration`. Planned target `src/accounting_integration/financial_statement_reference.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 2767.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Respect Accounting treatment and exact source amounts. Posting, report acceptance and elapsed time have independent evidence. Do not treat a candidate, provisional or unposted record as a verified actual; do not recompute an authoritative ledger. Bind the financial statement reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

Bind analytical reference to the exact Accounting-owned statement edition, period, basis and publication state. Calculation cannot approve a statement.

# Integration

```text
Accounting and Ledger Services qualified datasets
   ↓
financial statement reference
   ↓
read-only financial analysis
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible financial statement reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ReceiptMissing`, `AccountingBasisMismatch`, `UnknownCutoff`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LedgerReceiptRef`, `StatementEdition`, `AccountId`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Two editions display USD100 but differ in source population. Keep the exact statement ID and revision, and refuse substituting the unpublished edition for a published input.

Original acceptance context: Apply [H](../../ANALYTICS-ACCEPTANCE-151.md#h) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
