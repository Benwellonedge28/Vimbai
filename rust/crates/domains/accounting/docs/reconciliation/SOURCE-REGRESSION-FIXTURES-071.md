# Batch 071 — regression specifications

Unexecuted acceptance scenarios.

1. **Opening 1000, profit 250, dividends 100, prior adjustment 20, reserve transfer 50** — Closing retained earnings 1120.
2. **Reserve opening 100, inward 30, outward 10** — Closing 120.
3. **Two share classes 100 and 200** — Capital 300, not latest only.
4. **Future capital revision after cutoff** — Exclude from historical statement.
5. **Two revisions of same reserve** — Select effective revision, not sum both.
6. **Missing opening evidence** — Indeterminate, not zero.
7. **Uncommitted capital proposal** — Exclude from committed equity.
8. **Prior-period restatement** — Original and restated snapshots separately reproducible.
9. **Department A revenue 100, B revenue 200** — Combined 300, no reuse of same input.
10. **January allocation 40, February 60** — February report includes 60 only.
11. **Same start, different end dates** — Distinct cache identities.
12. **Same interval, new ledger watermark** — Invalidate or version cached result.
13. **Missing headcount** — Unavailable, not zero.
14. **Approved expense budget 100, actual expense 120** — Expense variance adverse 20 under declared convention.
15. **Zero revenue** — Margin undefined or explicit policy outcome, not fabricated zero.
16. **Duplicate department IDs** — Reject or deduplicate explicitly.
17. **Draft report with complete evidence** — Eligible for authorised approval.
18. **Approval against stale revision** — Conflict; no status mutation.
19. **Disclosure changed after approval** — New revision requires approval.
20. **Unknown report notes query** — NotFound, distinct from existing empty list.
21. **Concurrent note creation** — No lost disclosure index update.
22. **Equivalent approval retry** — Return original outcome.
23. **Caller impersonates reviewer** — Reject absent trusted authority.
24. **New valid statement definition** — No consumer-specific dispatch or fixed five-kind restriction.
