# Regression specifications 083 — not executed

1. **Two concurrent 80 settlements against 100** — At most 100 allocated; conflicting revision resolved, observed excess separately classified.
2. **Retry same payment after balance changed** — Original receipt returned.
3. **Two distinct equal payments same day** — Distinct occurrence identities accepted.
4. **Bank lookup transport failure** — Propagate error, no cash fallback.
5. **Actual payment 120 against 100** — 100 settlement and 20 evidenced advance or review.
6. **Historical payment before later charge** — Use effective snapshot and correction policy.
7. **Settlement in foreign currency** — Bind original and functional amounts and rate evidence.
8. **Receipt lost after commit** — Resolve authoritative outcome without repost.
9. **Self dependency** — Reject explicitly.
10. **Cycle A B A** — Reject explicitly.
11. **Acyclic chain 65 nodes** — Evaluate subject to configured budget, not fixed depth.
12. **Two revisions same name different jurisdictions** — Resolve by scope and effective time.
13. **Overlapping same-scope revisions** — Reject or explicit governed precedence.
14. **Edit previously used rate** — New immutable revision; old decision reproducible.
15. **Retire before already recognised event** — Review impact; no silent rewrite.
16. **Missing predecessor revision** — Indeterminate, no fabricated tax.
17. **Voucher fund A with account B** — Reject mismatched binding.
18. **Caller supplies approved_by** — Require trusted approval evidence.
19. **Voucher commit succeeds metadata fails** — Recover receipt without duplicate journal.
20. **Fund replenishment 100** — Transfer cash, no expense.
21. **Employee advance 50** — Recognise appropriate asset if policy permits.
22. **Fund balance differs from ledger** — Report discrepancy, no independent balance mutation.
23. **Reconciliation over 4000 entries** — Complete snapshot or explicit incomplete outcome.
24. **Protected snapshot contains invalid journal** — Reject certification.
