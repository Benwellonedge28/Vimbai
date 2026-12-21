<!-- Src International interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cross_border_cost_assignment.rs`, `exchange_rate_effect.rs`, `exchange_rate_reference.rs`, `functional_currency_reference.rs`, `inflation_adjustment_reference.rs`, `international_cost_comparison.rs`, `international_cost_reconciliation.rs`, `international_costing_profile.rs`, `multi_currency_cost.rs`, `reporting_currency_reference.rs`, `transaction_currency_reference.rs`. The pinned owner design declares `src/international/mod.rs` at line 2538.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Never sum mixed currencies before an authorized conversion. Qualify price currency, timestamp, direction and source. A paired transfer or elimination candidate never writes the counterparty ledger. Declare only these mapped child interfaces: `cross_border_cost_assignment.rs`, `exchange_rate_effect.rs`, `exchange_rate_reference.rs`, `functional_currency_reference.rs`, `inflation_adjustment_reference.rs`, `international_cost_comparison.rs`, `international_cost_reconciliation.rs`, `international_costing_profile.rs`, `multi_currency_cost.rs`, `reporting_currency_reference.rs`, `transaction_currency_reference.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `cross_border_cost_assignment.rs`, `exchange_rate_effect.rs`, `exchange_rate_reference.rs`, `functional_currency_reference.rs`, `inflation_adjustment_reference.rs`, `international_cost_comparison.rs`, `international_cost_reconciliation.rs`, `international_costing_profile.rs`, `multi_currency_cost.rs`, `reporting_currency_reference.rs`, `transaction_currency_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified currency/FX and paired entity evidence
   ↓
Src International interface composition
   ↓
cross-Book cost and elimination candidate review
~~~

# Scalability

No semantic limit is imposed on legitimate international module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`QuoteMissing`, `CurrencyMismatch`, `CounterpartyUnverified`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `FromBookId`, `ToBookId`, `Currency`, `QuoteId`, `QuoteDirection`, `EffectiveAt`, `PolicyRevision`, `IntercompanyRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a basket. If and only if an approved quote is 1.20 USD/EUR at cutoff, the USD view is USD 220 with both underlying amounts preserved. For this module, compare closure over `cross_border_cost_assignment.rs`, `exchange_rate_effect.rs`, `exchange_rate_reference.rs`, `functional_currency_reference.rs`, `inflation_adjustment_reference.rs`, `international_cost_comparison.rs`, `international_cost_reconciliation.rs`, `international_costing_profile.rs`, `multi_currency_cost.rs`, `reporting_currency_reference.rs`, `transaction_currency_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
