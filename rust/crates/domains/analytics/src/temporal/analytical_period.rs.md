<!-- Analytics analytical period contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the analytical period contract for Analytics `temporal`. Planned target `src/temporal/analytical_period.rs` appears in the pinned master at source line 913.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Use typed effective time, recording time and cutoff; separate calendar bucket and exact currency. FX view requires approved quote, direction, provenance and validity. Never sum unconverted currencies or silently use latest FX. Keep analytical period attached to the exact qualified temporal record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable

# Integration

~~~text
Calendar context and independently qualified FX quotes
   ↓
Analytics analytical period contract
   ↓
cross-period and cross-currency analytical views
~~~

# Scalability

No semantic limit is imposed on eligible analytical period inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write

# Errors

Return `QuoteUnavailable`, `CurrencyMismatch`, `AmbiguousTimeBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable

# Serialization

Version `PeriodId`, `CalendarRevision`, `Cutoff`, `Currency`, `QuoteDirection`, `QuoteEdition`, `SourceObservedAt`, `RecordedAt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: USD 100 plus EUR 100 stays a currency basket. Qualified rate 1.20 USD per EUR produces a USD 220 view, with original amounts preserved. The next day’s quote cannot rewrite that snapshot. Check the analytical period boundary against the named owner proof.
