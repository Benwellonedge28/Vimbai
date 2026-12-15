# Regression specifications 082

Unexecuted target scenarios.

| ID | Area | Input | Expected |
|---|---|---|---|
| 082-01 | Payroll | Equivalent retry after period closes | Return original verified receipt; no new journal |
| 082-02 | Payroll | Same reference changed gross | Conflict |
| 082-03 | Payroll | Two distinct runs same period | Both recognised once |
| 082-04 | Payroll | Negative ordinary deduction | Reject; signed correction uses separate intent |
| 082-05 | Payroll | Missing wages role | Explicit configuration error |
| 082-06 | Payroll | 5001 runs | Complete paginated history |
| 082-07 | Tax settlement | Opening 500 charge 200 payment 100 | Closing 600 |
| 082-08 | Tax settlement | Two equal payments same day distinct IDs | Both recorded once |
| 082-09 | Tax settlement | Retry same payment ID | Original receipt |
| 082-10 | Tax settlement | Payment exceeds liability with approved advance | Recognise excess separately |
| 082-11 | Tax settlement | Historical payment with later charge | Use effective-date snapshot |
| 082-12 | Tax settlement | Negative balance without refund entitlement | Do not certify reclaim |
| 082-13 | Tax settlement | Different authorities or currencies | No implicit netting |
| 082-14 | Tax settlement | Concurrent settlement | Revision conflict or safe retry |
| 082-15 | Tax settlement | Payment observed | No transfer initiation |
| 082-16 | Tax rules | Applicable rate above 100% supported by authoritative rule | No arbitrary cap |
| 082-17 | Tax rules | Taxable event outside sale/purchase | Evaluate authoritative applicability |
| 082-18 | Tax rules | Missing required predecessor | Indeterminate or reject |
| 082-19 | Tax rules | Cyclic dependencies | Reject |
| 082-20 | Tax rules | Historical rate revised | Original revision reproducible |
| 082-21 | Trading | 59000 net sales and 50000 cost | 9000 profit; 15.25% displayed margin |
| 082-22 | Trading | Zero net sales | Undefined margin |
| 082-23 | Trading | Opening stock 12345678901234.56 plus purchase 0.01 | Exact 12345678901234.57 cost with other terms zero |
| 082-24 | Trading | 501 statements | Complete scoped history |
