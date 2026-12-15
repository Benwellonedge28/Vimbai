# Batch 068 — unexecuted regression specifications

Each scenario requires authoritative scope, evidence and revision where applicable.

1. **Proposal** — Given: Create company; returned equity account suggestions lack registration receipt. Expected: Mark proposed; do not assert accounts exist.
2. **Currency** — Given: Missing functional currency. Expected: Require authoritative configuration or indeterminate.
3. **Framework** — Given: Missing reporting framework. Expected: Resolve approved policy; no silent IFRS.
4. **Patch** — Given: Update name only. Expected: Retain tax ID, office and parent.
5. **Clear** — Given: Explicit authorised parent removal. Expected: Record effective change and history.
6. **Ownership scope** — Given: Two entities share holder display name. Expected: Isolate by authoritative entity and holder IDs.
7. **Completeness** — Given: 1001 holders each one share. Expected: Denominator 1001; no truncated certification.
8. **Precision** — Given: Holdings 1 and 2 shares. Expected: Exact 1/3 and 2/3; display rounding separate.
9. **Overflow** — Given: Total share count exceeds i64. Expected: Use declared supported exact quantity or explicit resource error.
10. **Class** — Given: Ordinary and preference shares differ in rights. Expected: Do not infer voting control from total share count.
11. **Revision** — Given: Concurrent issuance during ownership read. Expected: Consistent snapshot or retry.
12. **Failure** — Given: Registration succeeds then percentage update fails. Expected: Recover projection without duplicate issuance.
13. **Capital** — Given: 100 issued at 2.50 paid per share. Expected: 250 exact, subject to verified issuance/payment.
14. **Unpaid** — Given: Authorised but unissued shares. Expected: No paid-up capital recognition.
15. **Department identity** — Given: Rename department with historical entries. Expected: Same stable ID; old name reproducible.
16. **Atomicity** — Given: Failure during department metadata update. Expected: Prior revision retained or committed new revision; no deletion gap.
17. **Cycle** — Given: A parent B, B parent A. Expected: Explicit cycle error; no repeated ancestors.
18. **Missing parent** — Given: Parent inaccessible or missing. Expected: Incomplete/indeterminate, no fabricated root.
19. **Hierarchy history** — Given: Department moves parent in July. Expected: June and August use respective effective edges.
20. **Allocation missing** — Given: Percentage absent. Expected: Missing evidence distinct from zero.
21. **Allocation residual** — Given: 100 split in three equal approved weights. Expected: Exact total 100 with explicit residual policy.
22. **Formula** — Given: Unvalidated custom formula. Expected: Reject or review; no arbitrary execution.
23. **Statement dates** — Given: June sheet recorded after July sheet. Expected: Effective July query selects July; recorded-latest query separate.
24. **Consumer neutrality** — Given: New authorised programme dimension. Expected: Same accounting interface; no consumer dispatch.
