# Regression specifications 045

Not executed. Use authoritative contracts and valid committed fixtures.

1. **Separate lines** — Given One committed entry with two lines; expect Exactly two canonical linked lines; no duplicated embedded authority.
2. **Debit edge** — Given Debit line references account A; expect Indexed query returns A only.
3. **Credit edge** — Given Credit line references B; expect Indexed query returns B only.
4. **Line ordering** — Given Read same entry twice; expect Stable line order and identities.
5. **Interrupted commit** — Given Failure between entry and line persistence; expect No partial committed journal.
6. **Large exact amount** — Given 123456789012345678901.55 on both sides; expect Exact six-decimal wire value.
7. **Unequal totals** — Given 10 debit and 10.01 credit; expect Reject through Core.
8. **Both sides** — Given One line debit and credit positive; expect Reject.
9. **Zero line** — Given Both sides zero; expect Reject.
10. **Negative line** — Given Negative debit; expect Reject.
11. **Single line** — Given Only one debit; expect Reject.
12. **Draft** — Given Draft 999 and committed 10; expect Balance 10.
13. **Abnormal balance** — Given Asset credit 25.50; expect Credit column 25.50.
14. **Corrupt history** — Given Unbalanced historical fixture; expect Explicit integrity failure; no certified statement.
15. **Unknown account** — Given Query nonexistent account; expect Not found distinct from empty.
16. **Empty account** — Given Existing account no movements; expect Complete empty result.
17. **Signed revenue** — Given Revenue credits 1000 debits 1500 with valid counterparts; expect Revenue -500.
18. **Signed expenses** — Given Expense debits 400 credits 1500 with valid counterparts; expect Expense -1100.
19. **Signed profit** — Given Combine signed revenue and expenses; expect Profit 600.
20. **Inventory movement** — Given Stock in 1000 out 120; expect Closing 880.
21. **Inventory interval** — Given Opening 400 movement 600; expect Closing 1000.
22. **Missing inventory mapping** — Given No inventory account configured; expect Explicit unavailable or not applicable.
23. **Missing quantities** — Given Only financial stock adjustments; expect Low-stock count unavailable.
24. **Book isolation** — Given Identical account numbers in two books; expect No cross-book records or totals.
