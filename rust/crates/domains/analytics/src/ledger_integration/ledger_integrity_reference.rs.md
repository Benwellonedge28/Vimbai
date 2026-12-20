<!-- Analytics ledger integrity reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the ledger integrity reference contract for Analytics `ledger_integration`. Planned target `src/ledger_integration/ledger_integrity_reference.rs` appears in the pinned master at source line 2795.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Respect Accounting treatment and exact source amounts. Posting, report acceptance and elapsed time have independent evidence. Do not treat a candidate, provisional or unposted record as a verified actual; do not recompute an authoritative ledger. Bind the ledger integrity reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
Accounting and Ledger Services qualified datasets
   ↓
Analytics ledger integrity reference contract
   ↓
read-only financial analysis
~~~

# Scalability

No semantic limit is imposed on eligible ledger integrity reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ReceiptMissing`, `AccountingBasisMismatch`, `UnknownCutoff`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LedgerReceiptRef`, `StatementEdition`, `AccountId`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** USD 100 posted and USD 40 awaiting receipt yields USD 100 qualified actual plus a separately labelled pending USD 40; role denial returns no protected figures. Verify the ledger integrity reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
