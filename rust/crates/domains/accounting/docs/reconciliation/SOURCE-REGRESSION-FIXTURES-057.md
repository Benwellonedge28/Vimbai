# Batch 057 regression specifications

Not executed. Each case requires authoritative before/after evidence and no unintended financial effects.

1. **Opening unknown account** — Reject without writes.
2. **Opening both sides** — Reject.
3. **Opening zero line** — Reject.
4. **Duplicate undimensioned account** — Reject ambiguous input.
5. **Distinct dimensions on same account** — Preserve provenance and exact totals.
6. **Empty opening request** — Reject.
7. **Missing opening date** — Reject.
8. **Equivalent opening retry** — Return original receipt.
9. **Changed opening retry** — Conflict.
10. **Absent opening** — Explicit uninitialised state.
11. **Prepayment 1200 release 100** — Remaining 1100.
12. **February release** — Recognise in applicable February interval.
13. **Equivalent release retry** — Original receipt, no duplicate.
14. **Different operation same release** — No duplicate recognition.
15. **Outside coverage** — Reject.
16. **Missing coverage** — Reject.
17. **Missing reference evidence** — Review.
18. **Suspense unknown destination** — Reject.
19. **Suspense self-clearing** — Reject.
20. **Missing direction** — Reject.
21. **Two identical amounts distinct items** — Independent clearings.
22. **Same item changed reference** — No duplicate clearing.
23. **Concurrent partial clearings exceeding balance** — At most authorised remaining amount committed.
24. **Unverified suspense item** — Review without posting.
