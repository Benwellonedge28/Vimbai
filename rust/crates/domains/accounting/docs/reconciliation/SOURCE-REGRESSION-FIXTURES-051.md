# Batch 051 — proposed regression specifications

Not executed.

1. **Atomic prepayment** — Given: Inject failure before commit. Expected: No journal, cash or register effect survives.
2. **Lost response** — Given: Commit then lose response. Expected: Same receipt recovered without new effects.
3. **Advanced tip** — Given: Concurrent unrelated posting advances tip. Expected: Revalidate and retry same identity.
4. **Unknown outcome** — Given: Receipt lookup unavailable. Expected: Indeterminate; no new identity.
5. **Legacy store** — Given: Atomic capability absent. Expected: Explicit unsupported outcome for protected write.
6. **Foreign precision** — Given: Rate exceeds lossless wire precision. Expected: Reject before posting or use declared lossless representation.
7. **Cash reconciliation** — Given: Converted cash differs from prepaid amount. Expected: Reject with exact discrepancy.
8. **Currency missing** — Given: No verified book or document currency. Expected: Explicit unresolved result, never USD default.
9. **Release retry** — Given: Same schedule occurrence submitted twice. Expected: One committed release.
10. **Shared reference** — Given: Two distinct prepayments share reference. Expected: Distinct stable recognition identities.
11. **Legacy reservation** — Given: Marker exists without verified journal. Expected: Disclose reserved versus committed amounts.
12. **Unknown period** — Given: Release marker absent from schedule. Expected: Review, not silent omission.
13. **Receivable gain** — Given: Carried 25500, received 27000. Expected: Cash debit 27000, receivable credit 25500, gain credit 1500.
14. **Payable loss** — Given: Carried 25500, paid 27000. Expected: Payable debit 25500, loss debit 1500, cash credit 27000.
15. **Difference only** — Given: Cash settlement already committed. Expected: Only evidenced residual posted; no cash duplication.
16. **Zero difference** — Given: Carried equals settled. Expected: Successful no-effect outcome.
17. **Partial settlement** — Given: Settlement exceeds outstanding position. Expected: Reject or approved separate treatment.
18. **Duplicate settlement** — Given: Same evidence submitted concurrently. Expected: One economic effect.
19. **Multi-currency** — Given: Two positions with different currency pairs. Expected: Use respective verified rates.
20. **Revaluation replay** — Given: Same snapshot and rate evidence. Expected: No duplicate gain or loss.
21. **Changed rate** — Given: New rate after committed revaluation. Expected: Incremental adjustment from authoritative carrying value.
22. **Nonmonetary item** — Given: Historical-cost item supplied. Expected: Apply selected policy, not automatic closing-rate restatement.
23. **Gross disclosure** — Given: Equal gain and loss. Expected: Preserve separate gross amounts.
24. **Historical report** — Given: Later revaluation after report snapshot. Expected: Earlier report remains reproducible.
