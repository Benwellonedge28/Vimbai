# Regression specifications 084

Unexecuted; all amounts use canonical Money and explicit currency.

| ID | Area | Given | Expected |
|---|---|---|---|
| 084-01 | Tax ledger | 150 charge, 60 reclaim | closing 90 |
| 084-02 | Tax ledger | opening 150, reclaim 60 | running and closing 90 |
| 084-03 | Tax ledger | payment 90 against 90 | closing zero |
| 084-04 | Tax ledger | equivalent retry after settlement | original receipt |
| 084-05 | Tax ledger | same operation changed amount | conflict |
| 084-06 | Tax ledger | two distinct equal payments | distinct identities |
| 084-07 | Tax ledger | payment 100 against 90 with advance evidence | 90 extinguished and 10 advance |
| 084-08 | Tax ledger | payment without evidence | review, no fabricated commitment |
| 084-09 | Tax rules | jurisdiction absent | indeterminate |
| 084-10 | Tax rules | expired verified rule | no current application |
| 084-11 | Tax rules | two jurisdictions | separate applicability evidence |
| 084-12 | Tax rules | withholding account missing | configuration error, no VAT fallback |
| 084-13 | Tax rules | provisioning failure | explicit error |
| 084-14 | Tax rules | existing approved rule during seed | unchanged |
| 084-15 | Tax rules | interrupted seed then retry | no duplicate rules |
| 084-16 | Tax rules | zero-rated and exempt | distinct classifications |
| 084-17 | Reconciliation | equal totals but no statement lines | incomplete |
| 084-18 | Reconciliation | offsetting unmatched movements | not reconciled |
| 084-19 | Reconciliation | verified complete matching | reconciled with evidence |
| 084-20 | Reconciliation | unknown bank charges | unknown not zero |
| 084-21 | Reconciliation | confirmed no bank charges | zero with evidence |
| 084-22 | Reconciliation | future journal movement | excluded from cutoff |
| 084-23 | Reconciliation | same date multiple lines | stable authoritative ordering |
| 084-24 | Reconciliation | more than 2000 historical revisions | complete latest scoped result |
