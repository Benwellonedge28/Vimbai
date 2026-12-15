# Batch 075 — regression specifications (not executed)

| ID | Input or condition | Expected outcome |
|---|---|---|
| 075-01 | Four applicable requirements; one fail, one warning, two missing | 0 pass, 1 fail, 1 warning, 2 indeterminate |
| 075-02 | Unknown framework | Explicit unsupported/indeterminate, not successful empty assessment |
| 075-03 | Verified requirement not applicable | Not applicable with evidence |
| 075-04 | Repeat identical assessment operation | Original outcome, no duplicate run |
| 075-05 | IFRS and US GAAP assessments for same entity | Both histories retained |
| 075-06 | Policy activation fails after preparation | Previous active revision remains |
| 075-07 | Already active standard | No duplicate transition |
| 075-08 | Changed payload under same operation ID | Conflict |
| 075-09 | Seed same chart twice | Second adds zero accounts |
| 075-10 | Existing renamed cash account | Name and identity preserved |
| 075-11 | Existing account number with incompatible role | Explicit conflict, no silent overwrite |
| 075-12 | Matching account beyond first 2000 rows | No duplicate account |
| 075-13 | Two concurrent seeds | One registered account per scoped identity |
| 075-14 | Interrupted seed | Resume missing accounts with completeness status |
| 075-15 | Unknown template identifier | Explicit resolution required; core only if selected policy permits |
| 075-16 | New consumer uses approved custom template | No Accounting source change |
| 075-17 | Revenue 1000, expenses 600 | Transfer profit 400 to retained earnings |
| 075-18 | Revenue 600, expenses 1000 | Debit retained earnings 400 |
| 075-19 | Revenue and expense both 600 | Close trading accounts; no retained earnings movement |
| 075-20 | Revenue debit net 100 and expense credit net 30 | Reverse signed movements; loss 70 |
| 075-21 | Fiscal interval July–June | Use configured interval, not calendar year |
| 075-22 | Journal commits but closing record write fails | Recover original receipt; no second transfer |
| 075-23 | Reopen and reclose after additional posting | Prior close remains historical; new revision required |
| 075-24 | Chart changes between activity and classification reads | Reject stale snapshot or retry consistently |
