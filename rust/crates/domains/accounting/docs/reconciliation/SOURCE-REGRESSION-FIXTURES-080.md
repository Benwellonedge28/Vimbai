# Regression specifications 080

Unexecuted target acceptance scenarios.

| ID | Area | Input | Expected |
|---|---|---|---|
| 080-01 | Depreciation | 250 charge | Dr expense 250, Cr accumulated 250 when expense policy applies |
| 080-02 | Depreciation | 250 and 80 in same interval | 330 exact, two attributable effects |
| 080-03 | Depreciation | October row during November batch | Excluded |
| 080-04 | Depreciation | 5001 pending rows | Complete paginated result or explicit incomplete |
| 080-05 | Depreciation | Missing link but committed receipt | Recover without repost |
| 080-06 | Depreciation | Nonempty link to wrong journal | Review, not committed |
| 080-07 | Depreciation | 0.000001 charge | Preserve exact amount |
| 080-08 | Depreciation | Eligible production asset charge | Capitalization per policy, not automatic expense |
| 080-09 | Payroll | Gross 10000, deductions 2950 | Net 7050; balanced intent |
| 080-10 | Payroll | Gross 10000, deductions 2950, employer 500 | Cost 10500; liabilities 7050 and 3450 |
| 080-11 | Payroll | Two beneficiaries same liability account | Distinct obligation identities |
| 080-12 | Payroll | Journal committed, register write interrupted | Recover original receipt |
| 080-13 | Payroll | Same run revision retried | No second posting |
| 080-14 | Payroll | Changed run under same identity | Conflict or authorised correction |
| 080-15 | Payroll | 5001 runs | Complete paginated history |
| 080-16 | Payroll | Settlement of 7050 net | Reduce obligation, no repeated expense |
| 080-17 | Tax | 150 output, 60 recoverable | 90 net movement for same scope |
| 080-18 | Tax | 300 recoverable, no output | -300 net movement, not automatic refund approval |
| 080-19 | Tax | No configured accounts | Indeterminate unless nonapplicability established |
| 080-20 | Tax | No trade, complete snapshot | Confirmed zero movement |
| 080-21 | Tax | Draft invoice with tax | Not evidence of committed tax movement |
| 080-22 | Tax | 4001 supporting documents | Complete evidence or explicit incomplete |
| 080-23 | Tax | Two jurisdictions or currencies | Separate totals unless authorised conversion/netting |
| 080-24 | Tax | Opening payable 200, movement 90, settlement 100 | Closing payable 190; movement not amount due |
