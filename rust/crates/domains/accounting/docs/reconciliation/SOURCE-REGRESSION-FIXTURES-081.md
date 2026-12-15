# Regression specifications 081 — unexecuted

| ID | Scenario | Expected |
|---|---|---|
| 081-01 DEP | Repeat same row after commit | Return original verified receipt; no new journal |
| 081-02 DEP | Missing depreciation role | Explicit configuration error; no mutation |
| 081-03 DEP | Asset renamed after posting | Same recognition identity and historical receipt |
| 081-04 DEP | Dangling journal link | Indeterminate or review, never posted |
| 081-05 DEP | Two assets with same name | Separate stable identities |
| 081-06 DEP | Outstanding amount 0.000001 | Exact amount retained |
| 081-07 PAY | Gross 10000, deductions 2950, employer 1000 | Debits 11000; credits 7050 and 3950 |
| 081-08 PAY | Gross 1000, authorised deductions 1000 | Zero staff payable; balanced obligation |
| 081-09 PAY | Deductions exceed gross without approved correction | Reject |
| 081-10 PAY | Two beneficiaries sharing liability account | Distinct obligation allocations |
| 081-11 PAY | Employer contributions folded into wages | Total 11000 and preserved split |
| 081-12 PAY | Retry after journal committed before register update | Recover receipt; no duplicate expense |
| 081-13 TAXLED | Opening 500, charge 200, payment 100 | Running 700 then 600; closing 600 |
| 081-14 TAXLED | Opening -50, charge 20 | Running -30 |
| 081-15 TAXLED | Two tax identities on same account | Both allocations preserved |
| 081-16 TAXLED | Mixed currency obligations | No unconverted aggregate |
| 081-17 TAXLED | Incomplete movement page | Explicit incomplete status |
| 081-18 TAXLED | Same timestamp movements | Stable authoritative order |
| 081-19 RULE | February 31 | Invalid calendar date |
| 081-20 RULE | 501 applicable rules | Complete pagination or explicit incomplete |
| 081-21 RULE | Cycle A depends on B and B on A | Reject evaluation |
| 081-22 RULE | Missing required predecessor | Indeterminate; no silent fallback |
| 081-23 RULE | Agent collects 150 tax on 1000 sale | Revenue 1000; tax liability 150 under applicable policy |
| 081-24 RULE | All legacy expense numbers occupied | Authorised configurable role resolution; no arbitrary range failure |
