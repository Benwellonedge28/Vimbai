# Tax Currency Corrections Reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 1,100 characters of each named source, not full bodies. Proposed corrections require upstream contract and test verification. No code changed. Preserve historical outputs using versioned migration; never duplicate common, calculations, ledger or domain authority.

| Source | Reconciliation requirement | Acceptance test |
|---|---|---|
| `document_currency.rs` | Preserve original currency and rate evidence; reuse common currency and authoritative rates. | Missing rate rejected; original and functional values traceable. |
| `fx_balances.rs` | Preserve unmatched settlements and disclosed proportional allocation; verify shared allocation. | Unmatched receipt never silently applied. |
| `expenses.rs` | Preserve tax-inclusive treatment and atomic cash/ledger linkage; consume tax facts. | Tax split and cash effect reconcile. |
| `opening_balances.rs` | Preserve balanced once-only opening and reversal; delegate posting integrity. | Retry one effect; imbalance rejected. |
| `stock_adjustments.rs` | Consume inventory count and valuation facts; accounting owns recognition only. | Shortage and surplus traceable to count. |
| `suspense.rs` | Reject unknown correction types in new contract; preserve legacy historical interpretation. | Unsupported type no posting. |
| `tax.rs` | Preserve ledger-derived totals; use semantic tax roles rather than name heuristics. | Renaming account does not change treatment. |
| `tax_ledger.rs` | Preserve running movements and payment posting; no independent ledger. | Opening plus movements equals closing. |
| `taxes.rs` | Preserve dated rates and dependency order; verify taxation/regulatory authority; reject cycles. | Historical rate reproducible; cyclic order rejected. |
