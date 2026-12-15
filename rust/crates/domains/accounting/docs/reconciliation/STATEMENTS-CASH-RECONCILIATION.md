# Statements Cash Reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 1,100 characters of each named source, not full bodies. Proposed corrections require upstream contract and test verification. No code changed. Preserve historical outputs using versioned migration; never duplicate common, calculations, ledger or domain authority.

| Source | Reconciliation requirement | Acceptance test |
|---|---|---|
| `balance_sheet.rs` | Remove denominator floor in new contract; retain legacy results; verify ratio owner. | Zero denominator explicitly undefined. |
| `bank_reconciliation.rs` | Preserve posted-only matching and unmatched proof; consume banking evidence. | Unmatched items explain difference exactly. |
| `cash_flow.rs` | Preserve immutable statements; avoid float conversion at exact money boundary. | Large decimal round trip exact. |
| `cash_flow_schedule.rs` | Include initial investment under versioned corrected policy; delegate reusable computation. | Initial outflow counted once; legacy output reproducible. |
| `cashbook.rs` | Replace USD special case with functional currency policy; reconcile status and balance semantics. | Non-USD book and pending entry tested. |
| `trading_account.rs` | Preserve trading statement semantics; verify reusable margin calculation owner. | Zero sales and cost components explicit. |
