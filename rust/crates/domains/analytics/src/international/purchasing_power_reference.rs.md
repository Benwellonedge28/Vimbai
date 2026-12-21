<!-- Analytics purchasing power reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the purchasing power reference contract for Analytics `international`. Planned target `src/international/purchasing_power_reference.rs` appears in the pinned master at source line 2387.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Use typed effective time, recording time and cutoff; separate calendar bucket and exact currency. FX view requires approved quote, direction, provenance and validity. Never sum unconverted currencies or silently use latest FX. Bind the purchasing power reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
Calendar context and independently qualified FX quotes
   ↓
Analytics purchasing power reference contract
   ↓
cross-period and cross-currency analytical views
~~~

# Scalability

No semantic limit is imposed on eligible purchasing power reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `QuoteUnavailable`, `CurrencyMismatch`, `AmbiguousTimeBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `PeriodId`, `CalendarRevision`, `Cutoff`, `Currency`, `QuoteDirection`, `QuoteEdition`, `SourceObservedAt`, `RecordedAt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** USD 100 plus EUR 100 stays a currency basket. Qualified rate 1.20 USD per EUR produces a USD 220 view, with original amounts preserved. The next day’s quote cannot rewrite that snapshot. Verify the purchasing power reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
