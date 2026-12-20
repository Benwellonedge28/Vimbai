<!-- Src International interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cross_border_performance.rs`, `currency_normalisation.rs`, `global_aggregation.rs`, `inflation_normalisation.rs`, `international_dataset.rs`, `international_profile.rs`, `international_programme_analysis.rs`, `jurisdiction_comparison.rs`, `multinational_comparison.rs`, `purchasing_power_reference.rs`, `regional_aggregation.rs`. The pinned owner design declares `src/international/mod.rs` at line 2381.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use typed effective time, recording time and cutoff; separate calendar bucket and exact currency. FX view requires approved quote, direction, provenance and validity. Never sum unconverted currencies or silently use latest FX. Expose these mapped children: `cross_border_performance.rs`, `currency_normalisation.rs`, `global_aggregation.rs`, `inflation_normalisation.rs`, `international_dataset.rs`, `international_profile.rs`, `international_programme_analysis.rs`, `jurisdiction_comparison.rs`, `multinational_comparison.rs`, `purchasing_power_reference.rs`, `regional_aggregation.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `cross_border_performance.rs`, `currency_normalisation.rs`, `global_aggregation.rs`, `inflation_normalisation.rs`, `international_dataset.rs`, `international_profile.rs`, `international_programme_analysis.rs`, `jurisdiction_comparison.rs`, `multinational_comparison.rs`, `purchasing_power_reference.rs`, `regional_aggregation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Calendar context and independently qualified FX quotes
   ↓
Src International interface composition
   ↓
cross-period and cross-currency analytical views
~~~

# Scalability

No semantic limit is imposed on eligible international module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `QuoteUnavailable`, `CurrencyMismatch`, `AmbiguousTimeBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `PeriodId`, `CalendarRevision`, `Cutoff`, `Currency`, `QuoteDirection`, `QuoteEdition`, `SourceObservedAt`, `RecordedAt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 100 plus EUR 100 stays a currency basket. Qualified rate 1.20 USD per EUR produces a USD 220 view, with original amounts preserved. The next day’s quote cannot rewrite that snapshot. For this module, compare closure over `cross_border_performance.rs`, `currency_normalisation.rs`, `global_aggregation.rs`, `inflation_normalisation.rs`, `international_dataset.rs`, `international_profile.rs`, `international_programme_analysis.rs`, `jurisdiction_comparison.rs`, `multinational_comparison.rs`, `purchasing_power_reference.rs`, `regional_aggregation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
