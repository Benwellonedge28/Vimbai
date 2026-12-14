# Collective domain reconciliation — checkpoint 25

Pinned commit: `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. MRM context `f3b54a10-dea1-450d-9679-57875ca4f451`. Inventory: 920 entries, 22 pages, 49 design documents. Opening portions only retrieved for 22; no complete document reads. No source files read in this phase. MRM unavailable on continuation. All dispositions provisional; no deletion or migration authorized.

## Package ownership matrix

| Package | Domain evidence | Required reconciliation |
|---|---|---|
| `advisory` | Finance, Investment | Separate recommendations and mandates from portfolio arithmetic; delegate generic return and optimisation algorithms to Common. |
| `assurance` | Audit | Audit owns conclusions and evidence; delegate generic sampling and confidence calculations to Statistics. |
| `budgeting` | Budgeting, Departmental | Budgeting owns approved assumptions and scenarios; preserve variance results, never fabricate missing actuals. |
| `capital_valuation` | Investment, Finance | Delegate DCF, IRR, returns and valuation to Common owners; preserve interfaces and test zero-rate cases. |
| `cost_accounting` | Costing | Section 1.3 explicitly assigns pure costing mathematics to this package. Candidate retention: equivalent units, labour/material/overhead variance and job settlement; delegate generic allocation and cost of capital. |
| `equity_payroll` | Equity, Payroll | Equity owns capital events; Payroll owns remuneration obligations. Pure parameter-driven arithmetic only; no independent employment policy. |
| `group_accounting` | Accounting | Section 3.1 assigns consolidation and elimination accounting to Accounting. Retain only numerical composition with explicit scope and supplied adjustments. |
| `ifrs` | Accounting, Assets, Environmental | Accounting owns recognition and measurement policy; delegate valuation, depreciation and statistical estimation to Common where equivalent. |
| `market_risk` | Risk, Investment | Risk design section 2.3 preserves stateless engines; delegate option pricing and statistical primitives; validate residual exposure and loss compositions. |
| `performance_measures` | Analytics, Departmental | Analytics owns interpretation and benchmarking; generic statistics delegated; no independent budget or accounting facts. |
| `ratios_statements` | Accounting, Analytics | Accounting owns statement semantics; Common owns generic ratio arithmetic. No independent ledger queries. |
| `reporting` | Reporting, Environmental | Reporting design explicitly prohibits reproducing reporting mathematics; retain only unique numerical transformations, not report presentation or ESG policy. |
| `tax` | Taxation | Taxation design identifies Calculations as mathematical authority; supplied rates and thresholds only; no default rates or statutory interpretation. |
| `tax_reporting` | Taxation, Reporting, Accounting | Share tax numerical kernels with tax package; no filing, reporting presentation or recognition policy. |
| `treasury_fx` | Treasury, Risk, Finance | Treasury design documents existing dependency and mathematical reuse; delegate generic FX, valuation and financial mathematics; no hardcoded rates. |
| `variance` | Costing, Budgeting, Departmental | Resolve overlapping labour/material/overhead variance with cost_accounting; preserve compatibility and reconcile budget-specific numerical composition. |

## Retrieval checkpoint

Partial (resume at offset 10001): accounting, costing, taxation, risk, analytics, budgeting, finance, treasury, reporting, payroll, investment, audit, assets, automation, banking, catalogue, compliance, contracts, data, departmental, environmental, equity.

Not retrieved (start at offset 1): human_resources, identity/DOMAINS-IDENTITY, identity/IDENTITY, insurance, inventory, invoicing, liabilities, logistics, maintenance, manufacturing, multimodal, npo, ownership, partnerships, payables, payments, pensions, procurement, projects, public_finance, purchases, receivables, sales, security, trade, transport, workflow.

## Acceptance gates

- Complete all document reads and reconcile conflicting domain ownership claims.
- Map every existing algorithm to one canonical owner and preserve input/output semantics, errors, precision, and compatibility.
- Prove numerical parity and edge cases before removing any duplicate.
- Keep all 300 findings open until evidence supports closure.
- Common, Domains and Ledger Core remain frozen. No repository writes.
