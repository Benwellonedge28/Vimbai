<!-- Reporting evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the reporting fixture for Analytics `tests/integration`. Planned target `tests/integration/reporting.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3791. The pinned owner design declares `tests/integration/reporting.rs` at line 3791.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Respect Accounting treatment and exact source amounts. Posting, report acceptance and elapsed time have independent evidence. Do not treat a candidate, provisional or unposted record as a verified actual; do not recompute an authoritative ledger. Use scoped synthetic fixtures for reporting; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
Accounting and Ledger Services qualified datasets
   ↓
Reporting evidence boundary
   ↓
read-only financial analysis
~~~

# Scalability

No semantic limit is imposed on eligible reporting inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ReceiptMissing`, `AccountingBasisMismatch`, `UnknownCutoff`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LedgerReceiptRef`, `StatementEdition`, `AccountId`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100 posted and USD 40 awaiting receipt yields USD 100 qualified actual plus a separately labelled pending USD 40; role denial returns no protected figures. At the reporting boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use scoped synthetic fixtures for reporting; record authorized query, complete baseline, exact expected value and a negative case. Compare the independent source result, not an inferred write.
