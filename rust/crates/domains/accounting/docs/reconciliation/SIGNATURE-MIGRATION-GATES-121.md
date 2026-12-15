# Signature migration gates 121

Proposed destinations; retain legacy signatures until caller and compiler evidence permits retirement. No upstream implementation changes.

| Functions (legacy families) | Destination / required gate |
|---|---|
| create/list petty cash funds and entries | treatments/cash.rs; authoritative account references, exact atomic receipt, stable occurrence identity; no separate balance |
| create/protected/list/latest bank reconciliation; reconcile | statements/reconciliation.rs; Ledger Services owns matching and evidence; protected input must bind authorised snapshot, not arbitrary caller journals |
| create/list statements of affairs; statement_of_affairs_on | statements/financial_position.rs; historical perimeter, completeness and denomination |
| create/list/get capital calculations | treatments/equity.rs; distinguish contributions, drawings and earnings, delegate arithmetic |
| create/list control accounts | statements/reconciliation.rs; authoritative subsidiary balances and signed movements |
| create/list receipts payments | treatments/cash.rs; internal transfers do not create revenue or expense |
| create/list single entry conversions | compatibility/migration.rs; source provenance, balanced proposed effects and authoritative commit |
| create/list profit estimations | policy/estimates.rs; explicit assumptions and provisional status, never actual results |
| tax_due, list_taxes, save_tax, retire_tax, seed_taxes, compute_tax | treatments/tax.rs compatibility; Taxation owns statutory rules and applicability; no fixed jurisdiction seed, missing evidence explicit, pure evaluation cannot provision accounts |
| tax_expense_account | engine/classification.rs; effective role resolution, ambiguous/missing account fails |

Acceptance gates (not executed): repeat petty cash command yields original receipt; internal transfer 300 from bank 1000 to cash 200 leaves total 1200; empty bank statement without completeness evidence cannot certify reconciliation; historical statement excludes later movements; capital contributions excluded from earnings; unknown tax rule fails explicitly; compute_tax has no storage mutation; single-entry conversion preserves original records. Common and Calculations design contracts only; no new numerical engine. All destinations provisional pending caller discovery.
