# Batch 063 regression specifications

Unexecuted acceptance scenarios.

1. **AR bands** — Given 100,200,300,400 across four bands; expect total 1000; each band exact.
2. **AR custom bands** — Given approved 0–7 and 8–14 day bands; expect classify by versioned policy.
3. **AR historical void** — Given invoice recognised Jan; reversed Feb; expect Jan snapshot retains debt.
4. **AR invalid date** — Given 25 November; expect explicit invalid input.
5. **AR default date** — Given last activity Nov 9; query Nov 25; expect disclose selected basis; never imply current.
6. **AR tie** — Given two customers owe 100; expect stable identity tie-break.
7. **AR credit only** — Given advance 120; no invoice; expect credit 120 visible.
8. **AR future receipt** — Given 500 debt; receipt after cutoff; expect 500 remains.
9. **Fact ambiguous customer** — Given two names contain Acme; expect ambiguous; no posting.
10. **Fact ambiguous supplier** — Given two Steel suppliers; expect ambiguous; no posting.
11. **Fact zero first** — Given first matching customer has zero; second owes 100; expect do not silently resolve or discard candidates.
12. **Fact account ambiguity** — Given two matching cash accounts; expect require selection.
13. **Fact stale snapshot** — Given obligation settled after selection; expect revision conflict; re-evaluate.
14. **Fact currency** — Given USD obligation and EUR receipt; expect explicit conversion/allocation evidence.
15. **Fact unknown identity** — Given no authoritative match; expect indeterminate; no posting.
16. **Fact replay** — Given same operation and evidence twice; expect same receipt; no duplicate effect.
17. **Reconciliation cutoff** — Given statement Jan31; posted Feb1 item; expect exclude Feb item.
18. **Reconciliation history** — Given item reconciled in February; expect January snapshot retains historical status.
19. **Reconciliation incomplete** — Given page budget exhausted; expect partial coverage, no certification.
20. **Cash variance** — Given expected 1000 actual 800; expect actual-minus-expected -200; movement 800 if receipt.
21. **Cash unknown** — Given expected 1000 actual missing; expect variance unknown, not -1000.
22. **Cash classification** — Given actual 50 unknown category; expect explicit unclassified 50; totals reconcile.
23. **Cash provenance** — Given caller actual 900; ledger actual 800; expect committed view 800; discrepancy disclosed.
24. **Cash currency** — Given USD 100 and EUR 100; expect separate currencies or evidenced conversion.
