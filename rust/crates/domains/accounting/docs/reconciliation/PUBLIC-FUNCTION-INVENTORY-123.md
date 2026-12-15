# Public function inventory 123
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Complete reads; top-level unrestricted public functions only. Proposed destinations are not implemented.

| Module | Blob | Functions | Destination |
|---|---|---|---|
| ageing | 82d502fa6899e2e6645a6b677322f131e90ca148 | none unrestricted | treatments receivables/payables; preserve internal helpers |
| document_currency | 4a0b0007dbbc04595fa753aba4e47c830df93bc1 | book_currency, in_book_money | treatments/foreign_currency; canonical Common conversion |
| exchange | e42bd492c01c6bf26602139aa5dbd83784e7f7ba | rate_side, exchange_differences | treatments/foreign_currency |
| trading_account | 06721c1c7279e54b3affa0a2e18608cbfcef2a8e | generate, list, get | statements/performance |
| cash_flow | b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f | generate, latest, history | statements/cash_flows |
| find | de1be055ecc52582b15f1f61e20f5b059b2568fe | find | api/queries; ledger services retrieval |
| progress | 2897593088cd6ecdf41b3c31551d45945e927a63 | progress | perspectives/management |
| suspense | ef766f769d4ace2c3a6f911a79f99992d46dc68f | analyze_suspense, clear_suspense, suspense_error_from_json | engine/correction_decision; compatibility/legacy_api |

15 functions; cumulative 224 across 39 modules. Tool call ceiling interrupted remaining reads; facts, measures, ledger_book and subsidiary_journals remain outstanding (module denominator requires reconciliation: 43 including private ageing, excluding lib). No compiler or caller verification.
