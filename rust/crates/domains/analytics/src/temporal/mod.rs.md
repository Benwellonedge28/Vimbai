<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `analytical_period.rs`, `calculation_time.rs`, `calendar_reference.rs`, `comparable_period.rs`, `cumulative_period.rs`, `effective_time.rs`, `fiscal_period_reference.rs`, `historical_cutoff.rs`, `knowledge_time.rs`, `moving_window.rs`, `observation_time.rs`, `period_alignment.rs`, `recording_time.rs`, `reporting_interval.rs`, `rolling_window.rs`, `temporal_reconstruction.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 912.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Use typed effective time, recording time and cutoff; separate calendar bucket and exact currency. FX view requires approved quote, direction, provenance and validity. Never sum unconverted currencies or silently use latest FX. Expose these mapped children: `analytical_period.rs`, `calculation_time.rs`, `calendar_reference.rs`, `comparable_period.rs`, `cumulative_period.rs`, `effective_time.rs`, `fiscal_period_reference.rs`, `historical_cutoff.rs`, `knowledge_time.rs`, `moving_window.rs`, `observation_time.rs`, `period_alignment.rs`, `recording_time.rs`, `reporting_interval.rs`, `rolling_window.rs`, `temporal_reconstruction.rs`. Module import does not execute work. Keep the previously verified interfaces `analytical_period.rs`, `calculation_time.rs`, `calendar_reference.rs`, `comparable_period.rs`, `cumulative_period.rs`, `effective_time.rs`, `fiscal_period_reference.rs`, `historical_cutoff.rs`, `knowledge_time.rs`, `moving_window.rs`, `observation_time.rs`, `period_alignment.rs`, `recording_time.rs`, `reporting_interval.rs`, `rolling_window.rs`, `temporal_reconstruction.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Calendar context and independently qualified FX quotes
   ↓
Src Temporal composition boundary
   ↓
cross-period and cross-currency analytical views
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `QuoteUnavailable`, `CurrencyMismatch`, `AmbiguousTimeBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `PeriodId`, `CalendarRevision`, `Cutoff`, `Currency`, `QuoteDirection`, `QuoteEdition`, `SourceObservedAt`, `RecordedAt`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 100 plus EUR 100 stays a currency basket. Qualified rate 1.20 USD per EUR produces a USD 220 view, with original amounts preserved. The next day’s quote cannot rewrite that snapshot. Exercise the composition with the verified neighboring interfaces `analytical_period.rs`, `calculation_time.rs`, `calendar_reference.rs`, `comparable_period.rs`, `cumulative_period.rs`, `effective_time.rs`, `fiscal_period_reference.rs`, `historical_cutoff.rs`, `knowledge_time.rs`, `moving_window.rs`, `observation_time.rs`, `period_alignment.rs`, `recording_time.rs`, `reporting_interval.rs`, `rolling_window.rs`, `temporal_reconstruction.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
