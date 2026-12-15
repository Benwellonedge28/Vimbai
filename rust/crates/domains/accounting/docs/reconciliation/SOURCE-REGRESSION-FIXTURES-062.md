# Regression specifications 062 — unexecuted

| ID | Input / condition | Expected |
|---|---|---|
| 062-01 | Receivable 500 less committed 200 | 300 outstanding |
| 062-02 | Receipt 620 against 500 | 120 separate credit |
| 062-03 | Future receipt 500 | historical debt unchanged |
| 062-04 | Future invoice | excluded from historical recognised position |
| 062-05 | Missing due date | disclosed policy basis or unaged |
| 062-06 | FIFO authorised | oldest eligible obligation first |
| 062-07 | FIFO not authorised | unallocated credit retained |
| 062-08 | Bills 500 and 300; 200 to second | 500 and 100 outstanding |
| 062-09 | Pending bill | operational view only absent recognition evidence |
| 062-10 | Void bill | exclude only according to effective reversal evidence |
| 062-11 | Invalid bill date | explicit incomplete position |
| 062-12 | Shared fact and report snapshot | identical obligation balances |
| 062-13 | Opening 1000; prior receipts 500; interval payments 200 | opening 1500 closing 1300 |
| 062-14 | Pending cash 200 | committed totals unchanged |
| 062-15 | Pending latest date | separate activity and committed dates |
| 062-16 | 10001 relevant movements | complete pagination or incomplete result |
| 062-17 | Statement cutoff before later receipt | later receipt excluded |
| 062-18 | Unknown cash account | refuse certification |
| 062-19 | Missing adjustment amount | validation error |
| 062-20 | Unexplained residual 50 | not certified as fully reconciled |
| 062-21 | Missing referenced entry | no completed transition |
| 062-22 | Untrusted reviewer or time | reject approval |
| 062-23 | Concurrent completion with stale revision | conflict without partial updates |
| 062-24 | Failure after first attempted update; retry | atomic rollback or original committed outcome |
