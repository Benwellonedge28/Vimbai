# Batch 060 — proposed regression fixtures

All unexecuted.

1. **AR duplicate reference** — Two customers share invoice A; missing customer evidence yields ambiguity, no allocation.
2. **AR future receipt** — Receipt after as-of excluded as future, not undated.
3. **AR credit only** — Receipt 120 with no invoice yields unapplied credit 120.
4. **AR overpayment** — Invoice 100 receipt 120 yields debt zero and credit 20.
5. **AR pending receipt** — Pending receipt cannot reduce committed debt.
6. **AR currency** — USD receipt cannot settle EUR obligation without conversion evidence.
7. **AR FIFO** — Unmarked receipt uses FIFO only with approved policy.
8. **AR due date** — Missing due date fallback labelled; nearest upcoming due selected correctly.
9. **AP duplicate number** — Two vendors bill A; each retains its own outstanding amount.
10. **AP missing match** — Missing authoritative obligation result is indeterminate, not paid.
11. **AP snapshot** — Concurrent payment between reads cannot mix watermarks.
12. **AP credit only** — Vendor advance without bill remains visible.
13. **AP pagination** — 5001 bills all represented or explicit incomplete result.
14. **AP as-of** — Explicit effective date and recording watermark reproduce historical report.
15. **AP shared position** — Fact and report consume same authoritative position contract.
16. **AP allocation retry** — Same settlement operation returns same allocation, no double reduction.
17. **Cash balance patch** — Direct current balance edit rejected; correction intent required.
18. **Cash opening patch** — Committed opening balance cannot be rewritten.
19. **Cash currency patch** — Currency change requires approved transition and historical evidence.
20. **Cash metadata** — Omitted bank name and account number remain unchanged.
21. **Cash account type** — Explicit noncash ledger account refused for cash purpose.
22. **Cash chart collision** — Full legacy numeric band does not wrap to occupied identity.
23. **Cash concurrent create** — Two provisional creations cannot claim same account identity.
24. **Cash lookup** — Account beyond first 1000 remains resolvable with authorised indexed query.
