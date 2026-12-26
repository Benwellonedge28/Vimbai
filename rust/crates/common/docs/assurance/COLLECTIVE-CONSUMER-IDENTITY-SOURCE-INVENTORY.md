# Batch 200 — Collective consumer identity reconciliation and source entry inventory

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Normalize backtick headings and Batch 193 path headings; do not count incidental dependency references. All 63 archived identities match the lockfile register exactly once. This certifies archived record coverage, not executable dependency resolution.

| Package | Qualification document suffix | Original heading | Source qualification |
|---|---|---|---|
| `vimbai-ledger-core` | 01 | kernel/ledger-core | Open |
| `vimbai_advisory` | 01 | calculations/advisory | Open |
| `vimbai_alerts` | 06 | vimbai_alerts | Open |
| `vimbai_api` | 07 | `vimbai_api` | Open |
| `vimbai_assets` | 02 | vimbai_assets | Open |
| `vimbai_assurance` | 01 | calculations/assurance | Open |
| `vimbai_automation` | 02 | vimbai_automation | Open |
| `vimbai_automation_hands` | 06 | vimbai_automation_hands | Open |
| `vimbai_bridge` | 07 | `vimbai_bridge` | Open |
| `vimbai_budgeting` | 01 | calculations/budgeting | Open |
| `vimbai_cache` | 05 | vimbai_cache | Open |
| `vimbai_capital_valuation` | 01 | calculations/capital_valuation | Open |
| `vimbai_cost_accounting` | 01 | calculations/cost_accounting | Open |
| `vimbai_documents` | 06 | vimbai_documents | Open |
| `vimbai_equity_payroll` | 01 | calculations/equity_payroll | Open |
| `vimbai_financial_integrity` | 07 | `vimbai_financial_integrity` | Open |
| `vimbai_group_accounting` | 01 | calculations/group_accounting | Open |
| `vimbai_ifrs` | 01 | calculations/ifrs | Open |
| `vimbai_ledger_services` | 01 | kernel/ledger-services | Open |
| `vimbai_market_risk` | 01 | calculations/market_risk | Open |
| `vimbai_notifications` | 05 | vimbai_notifications | Open |
| `vimbai_performance_measures` | 01 | calculations/performance_measures | Open |
| `vimbai_ratios_statements` | 01 | calculations/ratios_statements | Open |
| `vimbai_reporting` | 01 | calculations/reporting | Open |
| `vimbai_scale` | 07 | `vimbai_scale` | Open |
| `vimbai_service_accounting` | 01 | domains/accounting | Open |
| `vimbai_service_admin` | 06 | vimbai_service_admin | Open |
| `vimbai_service_analytics` | 02 | vimbai_service_analytics | Open |
| `vimbai_service_audit` | 02 | vimbai_service_audit | Open |
| `vimbai_service_banking` | 02 | vimbai_service_banking | Open |
| `vimbai_service_budgeting` | 02 | vimbai_service_budgeting | Open |
| `vimbai_service_compliance` | 02 | vimbai_service_compliance | Open |
| `vimbai_service_costing` | 02 | vimbai_service_costing | Open |
| `vimbai_service_data` | 03 | vimbai_service_data | Open |
| `vimbai_service_equity` | 03 | vimbai_service_equity | Open |
| `vimbai_service_events` | 05 | vimbai_service_events | Open |
| `vimbai_service_finance` | 03 | vimbai_service_finance | Open |
| `vimbai_service_identity` | 06 | vimbai_service_identity | Open |
| `vimbai_service_integrations` | 05 | vimbai_service_integrations | Open |
| `vimbai_service_invoicing` | 03 | vimbai_service_invoicing | Open |
| `vimbai_service_multimodal` | 06 | vimbai_service_multimodal | Open |
| `vimbai_service_npo` | 03 | vimbai_service_npo | Open |
| `vimbai_service_offline_sync` | 05 | vimbai_service_offline_sync | Open |
| `vimbai_service_partnerships` | 03 | vimbai_service_partnerships | Open |
| `vimbai_service_payables` | 03 | vimbai_service_payables | Open |
| `vimbai_service_payments` | 03 | vimbai_service_payments | Open |
| `vimbai_service_payroll` | 04 | vimbai_service_payroll | Open |
| `vimbai_service_receivables` | 04 | vimbai_service_receivables | Open |
| `vimbai_service_reporting` | 04 | vimbai_service_reporting | Open |
| `vimbai_service_security` | 04 | vimbai_service_security | Open |
| `vimbai_service_tax` | 04 | vimbai_service_tax | Open |
| `vimbai_service_treasury` | 04 | vimbai_service_treasury | Open |
| `vimbai_service_workflow` | 04 | vimbai_service_workflow | Open |
| `vimbai_sso` | 05 | vimbai_sso | Open |
| `vimbai_store` | 07 | `vimbai_store` | Open |
| `vimbai_sync` | 07 | `vimbai_sync` | Open |
| `vimbai_tax` | 01 | calculations/tax | Open |
| `vimbai_tax_reporting` | 01 | calculations/tax_reporting | Open |
| `vimbai_tenancy` | 05 | vimbai_tenancy | Open |
| `vimbai_treasury_fx` | 01 | calculations/treasury_fx | Open |
| `vimbai_variance` | 01 | calculations/variance | Open |
| `vimbai_webhooks` | 06 | vimbai_webhooks | Open |
| `vimbai_worker` | 07 | `vimbai_worker` | Open |

## Fresh crate-root source inspection

| Path under rust/crates | Git blob | Declared modules | Explicit Common token matches |
|---|---|---:|---:|
| kernel/ledger-core/src/lib.rs | cb8a40c66fbf9e23f024b88a51705eb0456ffba2 | 4 | 0 |
| kernel/ledger-services/src/lib.rs | d9af690eb48b300fda781120eabd609e006bfd77 | 5 | 0 |
| domains/accounting/src/lib.rs | 9ced1b51e9b70aa22997e1c3e1d716e12a691cce | 45 (root declarations) | 0 |

Search was lexical for vimbai_common or common:: in retrieved roots only. No absence of dependency inferred. Next inspect declared modules, nested modules, tests, build scripts, reexports and macro expansions. Record file/blob/line, dependency alias, symbol, call context, feature and target, FC provider, legacy semantics, migration test and reviewer. Resolve via Rust tooling before admission. Preserve Ledger Core authority and existing Money identity. Financial Integrity uses a dev dependency; API, Sync, Worker and Automation Hands alias Common. No tests executed.


## Batch 201 — Ledger Core consumer source qualification

Four pinned module files inspected; observed Common interfaces and proposed regression requirements are recorded in `assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md`. Preserve Money identity, legacy rounding/date/identifier compatibility and kernel hash-chain ownership. No source changes, executed Rust evidence or gate closure.


## Batch 202 - Ledger Services source qualification

Five declared modules retrieved at pinned commit. Money references in three modules; generic SHA-256 in integrity. Control account variance fallback at line 226 requires strict error qualification. See assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md. No gate closed.


## Batch 203 — Accounting source qualification I

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`. Receivables lines 340–341 convert parse errors to zero during sorting; qualify payable fallbacks separately. Preserve Money, date and currency interfaces. Bad-debt import scope remains unverified. Cumulative source files retrieved since Batch 200: 20. All gates remain open; no source changes or Rust execution.


## Batch 204 — Accounting source qualification II

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`. Cash flow lines 22 and 151 convert JSON through f64; departments line 273 defaults invalid percentages to zero. Qualify schedule padding separately. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 28. All gates remain open; no source changes or Rust execution.


## Batch 205 — Accounting source qualification III

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`. FX balances lines 328 and 331 substitute zero on read errors; FX revaluation line 42 delegates difference to Common. Expenses and Find reference scopes remain unverified. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 36. All gates remain open; no source changes or Rust execution.


## Batch 206 — Accounting source qualification IV

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`. Measures lines 344 and 350 substitute zero on parse errors; periods line 22 publicly re-exports month_of. Preserve Money and date interfaces. Cumulative source files retrieved since Batch 200: 44; Accounting modules 32/43. All gates remain open; no source changes or Rust execution.
