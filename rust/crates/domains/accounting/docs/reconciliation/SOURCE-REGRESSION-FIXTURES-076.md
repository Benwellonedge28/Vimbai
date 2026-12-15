# Batch 076 — proposed regression fixtures (not executed)

| ID | Scenario | Expected outcome |
|---|---|---|
| 076-01 | Rename sales | Same stable account receives sale |
| 076-02 | Legacy unique name | Resolve with migration evidence |
| 076-03 | Legacy ambiguous name | Review required; no posting |
| 076-04 | Duplicate role in same scope | Reject conflict |
| 076-05 | Role in distinct valid scope | Resolve by scope |
| 076-06 | Unknown role | Explicit unsupported outcome |
| 076-07 | Validated new role | Admit without consumer code |
| 076-08 | Role revision | Historical mapping reproducible |
| 076-09 | Policy replacement | Prior revision retained |
| 076-10 | Concurrent policy activation | Stale revision rejected |
| 076-11 | Missing policy | Not found or indeterminate |
| 076-12 | Framework mapping | Path framework validated |
| 076-13 | Conflicting mapping | Review; no silent selection |
| 076-14 | Revenue 1000 cost 300 | Retained earnings credit 700 |
| 076-15 | Revenue 200 cost 500 | Retained earnings debit 300 |
| 076-16 | Break-even | No net equity transfer |
| 076-17 | Closing entry | Exact debit equals credit |
| 076-18 | Missing balance indicator | Not certified |
| 076-19 | Closing transfer next year | Excluded from ordinary operating performance |
| 076-20 | Historical report | Prior year trading remains 700 |
| 076-21 | Receivable 1000 | Unchanged by close |
| 076-22 | Bank -300 | Unchanged by close |
| 076-23 | Equivalent closing retry | Original receipt; no second transfer |
| 076-24 | Late adjustment | Linked correction and stale report disclosure |
