<!-- Costing exchange rate effect contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the exchange rate effect contract for Costing `international`. Planned target `src/international/exchange_rate_effect.rs` appears in the pinned master at source line 2545.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Never sum mixed currencies before an authorized conversion. Qualify price currency, timestamp, direction and source. A paired transfer or elimination candidate never writes the counterparty ledger. Exchange rate effect carries numerator and denominator evidence and units whenever a ratio is involved. An absent or zero denominator must not silently produce zero.

# Integration

~~~text
qualified currency/FX and paired entity evidence
   ↓
Costing exchange rate effect contract
   ↓
cross-Book cost and elimination candidate review
~~~

# Scalability

No semantic limit is imposed on legitimate exchange rate effect inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`QuoteMissing`, `CurrencyMismatch`, `CounterpartyUnverified`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `FromBookId`, `ToBookId`, `Currency`, `QuoteId`, `QuoteDirection`, `EffectiveAt`, `PolicyRevision`, `IntercompanyRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** USD 100 and EUR 100 remain a basket. If and only if an approved quote is 1.20 USD/EUR at cutoff, the USD view is USD 220 with both underlying amounts preserved. Separate synthetic fixture: Compare an explicit exact zero exchange rate effect from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
