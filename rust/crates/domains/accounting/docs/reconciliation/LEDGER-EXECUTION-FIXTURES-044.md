# Batch 044 — existing regression reconciliation

Pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Accounting source characters 95001–105000 of ledger_book.rs (b731637df0705af6ef46e90deb17a36e310a53f0) and subsidiary_journals.rs (2ec9182d9e74ad57acaba8532a9bb11b6a430ba0). Test definitions inspected, not executed.

## Proposed acceptance scenarios

1. **R044-01: Signed period activity.** Preserve revenue 500, expense 300 and cash 200 for the observed sale/rent fixture.
2. **R044-02: Draft isolation.** Draft 900 and April posting 50 produce no March activity.
3. **R044-03: Cash sale and loan.** Preserve operating 500 and financing 2000, net 2500.
4. **R044-04: Rent outflow.** Preserve operating negative 300.
5. **R044-05: Equipment.** Preserve investing negative 800.
6. **R044-06: Opening cash.** Preserve opening 1000, movement 250, closing 1250; exclude April 999.
7. **R044-07: Draft cash.** No cash movement from draft 500.
8. **R044-08: Missing cash account.** Explicit unavailable configuration, not fabricated zero.
9. **R044-09: Cashbook discrepancy.** Preserve disclosure of ledger 250 versus cashbook 1200; compare matching snapshots.
10. **R044-10: Journal children.** Preserve two scoped line records linked to committed parent; test atomic failure.
11. **R044-11: Settlement.** Invoice 1000 and receipt 1000 clear debt without new revenue; reconcile both subsidiary views.
12. **R044-12: Missing money account.** Refuse receipt without authoritative account.
13. **R044-13: Disbursement.** Require appropriate approved treatment/account, not always expense.
14. **R044-14: Large exact amount.** Preserve 123456789012345678901.550000 exactly through wire and commitment.
15. **R044-15: Missing chart.** Reject missing purpose mapping; accept alternative account numbers.
16. **R044-16: Receivable ageing.** Correct fixed 30-day overdue rule using contractual due date; distinguish missing evidence.
17. **R044-17: Historical cutoff.** Exclude April invoice 999 from March snapshot containing invoice 100.
18. **R044-18: Payable source.** Preserve bill identity and amount 400; include authoritative vendor bills and settlements.
19. **R044-19: Calendar delegation.** Preserve leap day and year-boundary cases through Common declared contract.
20. **R044-20: Asset totals.** Preserve cost 105000, accumulated 13000, net 92000 for two recognised assets.
21. **R044-21: Disposed asset.** Retain historical row but exclude derecognised asset from current recognised totals.
22. **R044-22: Empty assets.** Return zero only for complete authorised empty snapshot.
23. **R044-23: Book isolation.** Extend existing isolation test to cross-book references and unauthorised queries.
24. **R044-24: Historical assets.** Correct date echo: require historical evidence or explicit unavailable result.

Run against supported adapters and authorised consumer-neutral interfaces; retain historical fixtures.