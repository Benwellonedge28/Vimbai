# Regression fixtures 027
All scenarios are proposed executable acceptance specifications, not executed tests. Use synthetic scoped fixtures and authoritative evidence; assert no mutation on rejected commands and receipt-bound effects on success.

| ID | Fixture | Expected result |
|---|---|---|
| 027-01 | Allowance 100, approved target 0 | Release 100 once; no write-off |
| 027-02 | Allowance 100, target 130 | Only 30 increase |
| 027-03 | Two approved exposure decisions same day | Distinct identities; no collision |
| 027-04 | Concurrent targets from same prior revision | Stale decision rejected or reevaluated |
| 027-05 | Historical allowance query after later adjustment | Historical snapshot unchanged |
| 027-06 | Tax account renamed | Purpose-based classification unchanged |
| 027-07 | Non-tax asset with tax in name | Excluded absent authoritative purpose |
| 027-08 | Tax liability settlement debit | Not input tax reclaim |
| 027-09 | 4001 posted tax entries | Complete result or explicit incomplete outcome |
| 027-10 | Invalid calendar date | Explicit validation error |
| 027-11 | Payroll expense mapped to liability account | Reject incorrect purpose |
| 027-12 | Two equally applicable payroll accounts | Explicit ambiguity, no posting |
| 027-13 | Approved gross 100, deductions 20, employer 10 | Expense 110; net liability 80; other liabilities 30 |
| 027-14 | Two payroll revisions same period | Approved correction linked to original; no duplicate expense |
| 027-15 | Dividend 100 with approved withholding 7 | Withholding 7, not fixed 10 |
| 027-16 | Share count malformed | Reject, not silently zero |
| 027-17 | Company history beyond 1000 rows | Complete scoped history or explicit incompleteness |
| 027-18 | Dividend intent returned but not committed | Not reported as posted |
| 027-19 | Retry after uncertain equity posting | Resolve original operation; no duplicate |
| 027-20 | Existing historical incorrect withholding | Preserve original; approved correction only |
