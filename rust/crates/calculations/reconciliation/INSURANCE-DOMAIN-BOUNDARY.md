# Insurance domain boundary — revision 51

Source: domains/insurance/INSURANCE-DESIGN.md, pinned ba0466dca2a0e33d60f482d6bab25210bc2128e7; complete continuation retrieval (112660 characters), selected ownership passages reviewed. Design evidence, not implementation verification.

The design assigns expected claims, life-contingent premiums, loss distributions, IBNR and claims development to Actuarial; commercial quotations and policy administration to Insurance. It explicitly warns against assuming a designed dependency is implemented. Pension accounting references require separate reconciliation.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Expected claims and life-contingent premiums | Delegate Actuarial | Compare reference vectors including zero exposure and survival endpoints; missing model is an error |
| IBNR and claims development | Delegate Actuarial | Preserve observation vintage, development periods and uncertainty; no invented missing cells |
| Probability and simulation | Delegate Statistics or Actuarial model | Explicit seed where applicable, model version and uncertainty; no duplicate generator |
| Deductible and settlement arithmetic | Retain only unique pure composition after comparison with Insurance | Explicit deductible, limit, eligible loss and ordering; test zero, boundary and excess loss; no coverage decision |
| Reinsurance allocation | Conditional specialised composition; Insurance supplies treaty semantics | Test layer attachment, exhaustion and gross/net conservation; no assumed treaty defaults |
| Loss ratios | Delegate generic ratio; retain only distinct financial composition | Match currency, exposure period and numerator basis; zero premium undefined |
| Discounted obligations | Financial Mathematics and Valuation | Explicit dates, curves and assumptions; no recognition decision |
| Pension overlap | Actuarial for life contingencies; Accounting for recognition | Compare equity_payroll/pension and group_accounting/pension before migration; preserve interfaces |

No insurance policy administration, claims adjudication, underwriting decisions, reserve approval, persistence, posting or scheduling in Calculations. Exact Money at authoritative monetary boundaries; approximate estimates retain uncertainty and cannot silently become posted amounts. Historical results retain original inputs, versions and rounding. No deletion or migration until canonical APIs, consumer inventory, equivalence and regression tests are verified. OVL-018, OVL-116 and OVL-210 remain open.
