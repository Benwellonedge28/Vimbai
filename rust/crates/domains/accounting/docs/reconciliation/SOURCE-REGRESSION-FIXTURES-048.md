# Batch 048 regression specifications

Not executed. Each case requires authoritative snapshot and evidence; fault cases require real adapter verification.

| ID | Area | Input / condition | Expected |
|---|---|---|---|
| 048-01 | Accrual | Retry same creation after lost response | Original verified receipt; no second journal |
| 048-02 | Accrual | Same identity changed amount | Conflict |
| 048-03 | Accrual | Two concurrent reversals | At most one committed reversal |
| 048-04 | Accrual | Retry with different reversal date | Conflict |
| 048-05 | Accrual | Origin stamp corrupted | Unverified outcome; no new posting |
| 048-06 | Accrual | Multiple linked reversals | Integrity incident; no arbitrary selection |
| 048-07 | Accrual | Legacy unstamped receipt with verified mirror | Explicit legacy evidence |
| 048-08 | Accrual | Noncalendar fiscal interval | Approved next interval date |
| 048-09 | Expense | Unpaid rent 1500 | Expense and payable; no cash |
| 048-10 | Expense | Paid expense lost response | Same journal cash and receipt identities |
| 048-11 | Expense | Cash effect fails during commit | No partial committed outcome |
| 048-12 | Expense | Legacy adapter lacks atomic capability | Reject or durable pending recovery; no false success |
| 048-13 | Expense | Foreign rate exceeds lossless wire scale | Explicit representation error |
| 048-14 | Expense | Cash carried amount differs from expense | Reject discrepancy |
| 048-15 | Expense | Currency requires three decimal places | Use approved rounding policy |
| 048-16 | Expense | Matching record beyond first 1000 | Complete filtered snapshot |
| 048-17 | Revenue | 200 price with standalone 80 and 20 | 160 and 40 |
| 048-18 | Revenue | 200 price with standalone 80 and missing | Approved estimate conserving 200 or unresolved |
| 048-19 | Revenue | Crash after journal before contract update | Recover same outcome without duplicate revenue |
| 048-20 | Revenue | Concurrent recognition same obligation revision | One accepted effect; stale revision conflict |
| 048-21 | Revenue | Earned but conditional right to payment | Policy-selected contract asset not automatic receivable |
| 048-22 | Revenue | Advance payment before satisfaction | Policy-selected liability; no premature revenue |
| 048-23 | Revenue | Independent recognition events same human reference | Distinct economic identities |
| 048-24 | Revenue | Company contracts beyond first 1000 | Complete scoped totals |
