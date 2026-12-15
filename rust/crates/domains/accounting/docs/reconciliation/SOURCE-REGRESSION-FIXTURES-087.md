# Regression fixtures 087 (unexecuted)
1. Cash 200 bank 1000, transfer 300 bank to cash: cash 500 bank 700 total 1200, no income.
2. Cash receipt 50 increases cash only.
3. Bank payment 80 reduces bank only.
4. Unknown direction: review, not payment.
5. Unknown category: explicit unclassified subtotal or refusal; no silent omission.
6. Missing opening snapshot: incomplete, not zero.
7. Duplicate transfer occurrence: one committed effect.
8. Transfer across currencies: explicit rate, carrying amounts and FX treatment.
9. Transfer across entities: do not eliminate outside consolidation perimeter.
10. Receipt 100 with capital classification: no automatic revenue.
11. Capital closing 1200 opening 1000 drawings 100 contributions 200: earnings 100 given complete evidence.
12. Incomplete valuation evidence: provisional earnings only.
13. Due today: not overdue under legacy policy.
14. Legacy days 1,30,31,60,61,90,91 map to expected bands.
15. Custom 7/14/28-day bands: both AR and AP use same revision.
16. Overlapping bands: reject configuration.
17. Gap in bands: reject or explicit unclassified policy.
18. Invalid due date: review, not current.
19. Unknown lifecycle state: indeterminate, not automatically outstanding.
20. Historical ageing: later cancellation does not erase earlier valid position.
21. Gross 100000 legacy tax split: 86580.09 + 13419.91 exactly.
22. Compound gross 1000 legacy split: 848.82 + 131.57 + 19.61 exactly.
23. Two taxes sharing one account: retain distinct obligation identities.
24. Missing account mapping: no posting and no implicit provisioning during evaluation.
