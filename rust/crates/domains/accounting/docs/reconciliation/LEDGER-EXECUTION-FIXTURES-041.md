# Regression specifications 041

Not executed.

1. **No start date** — Opening zero; movements counted once.
2. **Opening 100 debit, movement 20 debit and 5 credit** — Closing 115.
3. **Draft 50** — Excluded from financial totals.
4. **Debit-normal account with net credit 30** — Trial balance credit 30.
5. **Credit-normal account with net debit 30** — Trial balance debit 30.
6. **Same date and timestamp, two entries** — Stable sequence and line ordering.
7. **Start after end** — Explicit invalid interval.
8. **Invalid date** — Reject, not lexical interpretation.
9. **Chart changes during query** — Single consistent revision or retry.
10. **Journal changes during query** — Single recording watermark.
11. **Missing historical account** — Incomplete evidence, not silent omission.
12. **Balanced pair omitted** — Completeness fails despite equal totals.
13. **Single account filter** — Scope labelled; no whole-book proof.
14. **Large journal and chart** — Indexed bounded processing, no truncation.
15. **Inventory account supplied by name** — Resolve canonical identity.
16. **Multiple inventory accounts** — Complete distinct aggregation.
17. **Inventory revaluation debit** — Value movement, not physical receipt.
18. **No quantity evidence** — Low-stock unavailable.
19. **Two adjustment items** — Count labelled adjustment items only.
20. **No inventory account** — Not configured, not certified zero.
21. **Inventory movement 0.000001** — Exact value retained.
22. **Inactive but recognised asset** — Not automatically disposed.
23. **Historical asset report** — Historical register and ledger snapshot required.
24. **Foreign sale and return** — Preserve original currency and authorised carrying effects.
