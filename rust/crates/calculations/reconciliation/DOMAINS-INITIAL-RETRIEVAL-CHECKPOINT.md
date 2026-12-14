# Domains collective reconciliation — initial retrieval checkpoint

Pinned commit: ba0466dca2a0e33d60f482d6bab25210bc2128e7. MRM context f3b54a10-dea1-450d-9679-57875ca4f451. Inventory: 920 entries, 22 pages, 49 designs across 48 domains. Opening 10,000 characters retrieved for each; full reads pending at offset 10001. No source code read in this phase. No finding closed.

## Additional evidence since revision 25 checkpoint

| Design | Evidence and controlling provisional treatment |
|---|---|
| Human Resources | Payroll owns remuneration and deductions; no employment policy in Calculations. |
| Domains Identity | Equity owns shareholding semantics. |
| Identity | No mathematical authority established. |
| Insurance | Actuarial and Statistics foundations; specialised residual only. |
| Inventory | Explicit existing cost_accounting reuse, including equivalent units and material variance. |
| Invoicing | Taxation owns tax applicability; Common Money. |
| Liabilities | Lease, provisions, pensions overlap; reconcile exact monetary inputs and schedules. |
| Logistics | Unresolved. |
| Maintenance | Unresolved. |
| Manufacturing | Reuse Costing and cost_accounting settlement; no duplicate production costing. |
| Multimodal | Unresolved. |
| NPO | No duplication of financial domains. |
| Ownership | Share registry, partnership, consolidation, mergers and capital gains overlap; exact ownership proportions. |
| Partnerships | Unresolved. |
| Payables | Unresolved. |
| Payments | Unresolved. |
| Pensions | Explicit duplication of pension roll-forward in equity_payroll and group_accounting; preserve both interfaces until equivalence established. |
| Procurement | Unresolved. |
| Projects | Reuse cost_accounting settlement; investment portfolio semantics outside Projects. |
| Public Finance | Unresolved. |
| Purchases | Unresolved. |
| Receivables | Independent authoritative ledger reconciliation required; internal arithmetic is insufficient. |
| Sales | Costing dependency indicated; detailed boundary pending. |
| Security | R5 permits domain dependency on calculations; no reverse dependency authorised. |
| Trade | Taxation owns authoritative tax and duty determination. |
| Transport | Do not reproduce floating-point inventory valuation arithmetic. |
| Workflow | Unresolved. |

## Acceptance gates
Full document continuation, per-algorithm ownership, canonical API availability, exactness and error contracts, parity tests, consumer migration, and all 300 findings remain open. Do not delete or relocate any implementation based on this checkpoint. Common, Domains and Ledger Core are frozen.
