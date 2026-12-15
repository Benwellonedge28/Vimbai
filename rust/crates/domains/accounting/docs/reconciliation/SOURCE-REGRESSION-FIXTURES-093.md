# Batch 093 — 24 proposed regression scenarios

Not executed.

1. **Reverse dependency order:** C depends on B, B on A=100; B=A−20, C=B−10; C=70 regardless of storage order.
2. **Deep DAG:** A chain of 100 valid definitions evaluates within configured resource budget, not a fixed two-pass limit.
3. **Cycle:** A depends on B and B on A: reject with cycle evidence.
4. **Self cycle:** A depends on A: reject.
5. **Missing dependency:** Unknown referenced ID returns unresolved, not zero.
6. **Independent branch:** Invalid A does not suppress unrelated valid B.
7. **Dependent failure:** C depending on invalid A reports upstream failure.
8. **Count typing:** Count 5 minus count 2 yields count 3 under supported definition.
9. **Unit mismatch:** Money minus count rejected.
10. **Currency mismatch:** USD 100 minus EUR 20 requires explicit conversion evidence.
11. **Percentage typing:** Percentage cannot be silently treated as money.
12. **Zero denominator:** 0/0 is undefined.
13. **Nonzero numerator:** 10/0 is undefined.
14. **Precision:** 1/3 percentage uses explicit rounding policy and records it.
15. **Definition revision:** Historical query uses applicable immutable definition revision.
16. **Extension field:** Unknown required definition field fails compatibility validation.
17. **Agency tax:** Gross 1150 with agency tax 150 yields revenue 1000 and liability 150.
18. **Principal tax:** Different evidenced principal treatment follows selected accounting policy, not agency default.
19. **Open period:** Committed profit available before period closure.
20. **Draft exclusion:** Draft 300 does not increase committed revenue.
21. **Comparison duration:** March 31 versus February 28 exposes 31 and 28 days.
22. **Historical cash:** April receipt excluded from March snapshot.
23. **Confirmed absence:** Complete empty cash-account snapshot yields verified zero.
24. **Incomplete absence:** Unavailable cash-account snapshot yields incomplete, not zero.
