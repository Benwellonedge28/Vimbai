# Batch 085 — regression specifications (not executed)

1. **Capital opening 10000, contributions 3000, withdrawals 1000, result zero** — Closing 12000.
2. **Opening 100, contribution 20, loss 30** — Closing 90.
3. **Opening 100, withdrawal 20, profit zero** — Closing 80.
4. **Profit supplied both as movement and aggregate** — Count once or reject inconsistent input.
5. **Conflicting profit and loss summaries** — Require reconciled signed result.
6. **Unknown capital movement** — Review, no silent omission.
7. **Capital movement in another currency** — Require explicit conversion evidence.
8. **Two statements on same date** — Select explicit revision.
9. **Statement missing valuation basis** — Provisional or review.
10. **Statement retrieval beyond 2000** — Complete pagination.
11. **No selected taxes with mandatory applicability** — Unresolved, not confirmed zero.
12. **Verified exempt transaction** — Zero tax with evidence.
13. **Zero-rated transaction** — Distinct from exempt.
14. **Fully discounted document** — Evaluate applicable rule.
15. **Credit note linked to original invoice** — Evaluate signed correction.
16. **Both gross and net conflict** — Reject ambiguity.
17. **Discount aliases conflict** — Reject ambiguity.
18. **Invalid calendar day** — Reject via declared calendar contract.
19. **Tax settlement in closed period** — Reject or authorised correction path.
20. **Missing tax account** — Explicit configuration error.
21. **Multiple tax accounts without selection** — Require obligation selection.
22. **Payment from same tax account** — Reject invalid effect.
23. **Cash fallback without payment evidence** — Require authoritative source account.
24. **Retry after liability extinguished** — Return original verified receipt.
