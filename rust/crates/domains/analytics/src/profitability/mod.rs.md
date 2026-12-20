<!-- Src Profitability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contribution_margin.rs`, `customer_profitability.rs`, `dupont_analysis.rs`, `ebit_margin.rs`, `ebitda_margin.rs`, `economic_profit_reference.rs`, `gross_profit_margin.rs`, `net_profit_margin.rs`, `operating_profit_margin.rs`, `product_profitability.rs`, `profitability_drivers.rs`, `project_profitability.rs`, `return_on_assets.rs`, `return_on_capital_employed.rs`, `return_on_equity.rs`, `return_on_invested_capital.rs`, `segment_profitability.rs`. The pinned owner design declares `src/profitability/mod.rs` at line 1302.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Respect Accounting treatment and exact source amounts. Posting, report acceptance and elapsed time have independent evidence. Do not treat a candidate, provisional or unposted record as a verified actual; do not recompute an authoritative ledger. Expose these mapped children: `contribution_margin.rs`, `customer_profitability.rs`, `dupont_analysis.rs`, `ebit_margin.rs`, `ebitda_margin.rs`, `economic_profit_reference.rs`, `gross_profit_margin.rs`, `net_profit_margin.rs`, `operating_profit_margin.rs`, `product_profitability.rs`, `profitability_drivers.rs`, `project_profitability.rs`, `return_on_assets.rs`, `return_on_capital_employed.rs`, `return_on_equity.rs`, `return_on_invested_capital.rs`, `segment_profitability.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `contribution_margin.rs`, `customer_profitability.rs`, `dupont_analysis.rs`, `ebit_margin.rs`, `ebitda_margin.rs`, `economic_profit_reference.rs`, `gross_profit_margin.rs`, `net_profit_margin.rs`, `operating_profit_margin.rs`, `product_profitability.rs`, `profitability_drivers.rs`, `project_profitability.rs`, `return_on_assets.rs`, `return_on_capital_employed.rs`, `return_on_equity.rs`, `return_on_invested_capital.rs`, `segment_profitability.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting and Ledger Services qualified datasets
   ↓
Src Profitability interface composition
   ↓
read-only financial analysis
~~~

# Scalability

No semantic limit is imposed on eligible profitability module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ReceiptMissing`, `AccountingBasisMismatch`, `UnknownCutoff`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LedgerReceiptRef`, `StatementEdition`, `AccountId`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 100 posted and USD 40 awaiting receipt yields USD 100 qualified actual plus a separately labelled pending USD 40; role denial returns no protected figures. For this module, compare closure over `contribution_margin.rs`, `customer_profitability.rs`, `dupont_analysis.rs`, `ebit_margin.rs`, `ebitda_margin.rs`, `economic_profit_reference.rs`, `gross_profit_margin.rs`, `net_profit_margin.rs`, `operating_profit_margin.rs`, `product_profitability.rs`, `profitability_drivers.rs`, `project_profitability.rs`, `return_on_assets.rs`, `return_on_capital_employed.rs`, `return_on_equity.rs`, `return_on_invested_capital.rs`, `segment_profitability.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
