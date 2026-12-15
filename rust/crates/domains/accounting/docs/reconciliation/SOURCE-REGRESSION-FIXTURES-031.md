# Regression fixtures 031 (proposed, not executed)
Each case uses a scoped snapshot, exact Money and versioned policy. Assert no unintended posting, and preserve historical outputs under legacy version.

| ID | Input | Expected |
|---|---|---|
| 031-01 | 5001 invoices | Complete total or explicit incomplete result |
| 031-02 | 5001 receipts | No silent omission |
| 031-03 | 5001 bills | Complete obligation view |
| 031-04 | 5001 payments | Complete settlement view |
| 031-05 | Two vendors share bill number; vendor missing | Ambiguous, no allocation |
| 031-06 | Named bill with wrong vendor | Reject allocation |
| 031-07 | Same reference different currency | No implicit settlement |
| 031-08 | Undated bill | Disclosed unresolved evidence |
| 031-09 | Future receipt | Excluded from earlier snapshot |
| 031-10 | Pending invoice | Not committed receivable absent recognition evidence |
| 031-11 | Overpayment | Separate unapplied credit |
| 031-12 | Missing due date | Disclosed policy fallback |
| 031-13 | 2026-02-30 statement date | Invalid calendar date |
| 031-14 | Two identical matching candidates | Ambiguity retained |
| 031-15 | Unexplained reconciliation residual | Explicit discrepancy, no forced balance |
| 031-16 | Unknown petty cash category | No fallback account posting |
| 031-17 | Committed petty cash expenditure | Cash position reflects receipt once |
| 031-18 | Opening capital 100, contribution 20, withdrawal 5, no profit | Closing capital 115 |
| 031-19 | Control account opening 100, debit 20 | Before 100, after 120 |
| 031-20 | Cash-to-bank transfer 50 | Cash decreases 50, bank increases 50, aggregate unchanged |
| 031-21 | 2001 working papers, filter selects oldest | Complete scoped result |
| 031-22 | Incomplete single-entry conversion evidence | Provisional or review, not invented balances |
