# Regression specifications 052 (not executed)

1. **Verified release** — Given matching persisted receipt and journal; expect return committed receipt without posting.
2. **Tampered release** — Given journal stamp mismatch; expect review; no new posting.
3. **Receipt mismatch** — Given persisted amount differs from reconstructed amount; expect review.
4. **Duplicate marker** — Given two receipts for same occurrence; expect reserve once; review.
5. **Unverified reservation** — Given 100 total, 30 reserved without evidence; expect verified balance remains distinct from available 70.
6. **Missing schedule** — Given release unknown occurrence; expect reject.
7. **Zero share** — Given zero scheduled amount; expect no financial posting; explicit outcome.
8. **Nonmonthly schedule** — Given weekly coverage; expect recognize by stable occurrence.
9. **Concurrent release** — Given two requests same occurrence; expect one commit, equivalent replay.
10. **Different release intent** — Given same operation ID changed amount; expect conflict.
11. **Legacy ambiguity** — Given two journals match reference; expect review.
12. **Exact partial allocation** — Given 1000 units carried 25500, pay 400 at 27; expect clear 10200, cash 10800.
13. **Final residual** — Given three settlements of 1 unit against carrying 1.00; expect sum cleared exactly 1.00.
14. **Overpayment** — Given remaining 100 units, request 101; expect reject or explicit excess treatment.
15. **Concurrent settlement** — Given two requests consume same remaining units; expect revision conflict prevents excess.
16. **Precision** — Given three-decimal currency; expect use approved precision not fixed cents.
17. **FX-only gain** — Given cash already recorded; expect no second cash movement.
18. **FX-only retry** — Given same adjustment identity; expect original receipt.
19. **Duplicate representation** — Given same payment in journal and cashbook; expect count once.
20. **Direction collision** — Given sale and bill same reference/currency; expect match only intended obligation.
21. **Counterparty collision** — Given two customers same reference; expect no ambiguous allocation.
22. **Uncommitted cash** — Given draft or void cash record; expect exclude from committed settlement.
23. **Missing rate** — Given foreign document without verified rate; expect incomplete evidence not silent omission.
24. **Large history** — Given 4001+ documents and settlements; expect complete stable snapshot or explicit partial result.
