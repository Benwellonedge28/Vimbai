# Receivables boundary — Revision 69
Source: rust/crates/domains/receivables/RECEIVABLES-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 110,437 characters; selected passages reviewed.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Ageing | Calendar supplies duration; Receivables supplies bucket definitions | Same due date and assessment date reproduce same bucket; no incremental ageing or fixed buckets |
| Allocation | Common exact allocation; Receivables supplies eligible obligations | Receipt 100 split 60 and 40 conserves total; reject 101; concurrency outside math |
| Discounts | Common Money; domain supplies recognised adjustments | 100 less 5 approved discount less 95 receipt = 0 |
| Expected credit loss | Reconcile market_risk credit and IFRS impairment candidates; Risk supplies estimates; Valuation supplies measurement | 100000 x .05 x .4 = 2000 before discounting; reject invalid probabilities; no assumed IFRS compliance |
| Allowance roll-forward | Existing specialised arithmetic candidate; Accounting supplies recognised movements | Opening 100 plus 20 increase less 10 reversal = 110; gross receivable unchanged by allowance alone |
| Discounting | Common Financial Mathematics and Valuation | Explicit cash-flow dates, rate basis and scenario weights; missing input is not zero |
| Collection ratios | Existing ratios_statements candidate; Analytics/Receivables supplies methodology | 80 collected / 100 eligible = 80%; zero denominator undefined |
| Control comparison | Pure difference only; Accounting supplies independently sourced control balance | 1000 subledger vs 990 GL = 10; comparing two debtor-derived totals cannot establish GL reconciliation |

Do not implement debtor records, collections, write-off decisions, recognition, allocation concurrency or ledger replay. Reconcile provision.rs, doubtful.rs and rates.rs lifecycle in Receivables only as external dependency; no duplicate exposure populations. No 2000-record truncation: mathematical aggregates consume complete explicitly scoped populations or report incomplete results; streaming equivalence required. Preserve historical evidence and consumers until canonical APIs and equivalence verified. OVL-073,077,116,150,210 remain open. No new package; Common, Domains and Ledger Core unchanged.
