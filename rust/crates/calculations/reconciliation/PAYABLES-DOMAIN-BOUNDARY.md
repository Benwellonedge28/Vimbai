# Payables boundary — Revision 62

Source: rust/crates/domains/payables/PAYABLES-DESIGN.md, pinned ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 92,874 characters; selected passages reviewed. Design identifies discounts without balance reduction, implicit oldest-first allocation, configurable ageing and rejection of unexplained over-allocation.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Settlement arithmetic | Delegate exact Money; retain only unique composition | 1000 - 20 - 600 = 380 with confirmed inputs; no recognition decision |
| Partial allocation | Delegate Common allocation | 100 split equally yields 33.34,33.33,33.33 under explicit tie order; conserve amount |
| Over-allocation | Reject numerical capacity violation | 110 allocated to 100 capacity fails; excess cash requires explicit separate treatment |
| Ageing | Calendar duration; Payables supplies bucket edges | Exact boundary assigned once; future due date distinct from overdue; missing date error |
| Discounts and penalties | Payables supplies eligibility and terms; Financial Math supplies interest | No automatic discount or fixed rate; explicit day count |
| FX | Delegate Financial Math and Market Data | Missing quote fails; explicit direction and observation date; no implicit unity |
| Working capital ratios | Preserve unique compositions pending equivalence | Zero denominator undefined; consistent period and currency; no fabricated balances |
| Reconciliation | Pure numerical difference only | Zero difference not proof of settlement; no ledger access or duplicate balance authority |

No state, policy lookup, posting, creditor instructions interpretation or payment execution inside Calculations. Concurrency and allocation claims belong to Payables and authoritative transaction infrastructure. Historical inputs include policy version, effective date, rounding and settlement evidence references supplied by caller. Preserve existing APIs until canonical availability and regression equivalence are verified. OVL-065,066,073,116,210 remain open. No new package justified; no Common, domain or ledger changes.
