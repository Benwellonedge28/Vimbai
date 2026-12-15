# Regression fixtures 029
All scenarios proposed, not executed. Use exact Common Money and declared precision; verify ledger receipts and unchanged history.

| ID | Input or condition | Expected result |
|---|---|---|
| O01 | Unbalanced opening import | Reject without effects |
| O02 | Same approved import retried | Original receipt, no second opening |
| O03 | Same identity changed amounts | Conflict |
| O04 | Opening account repeated across distinct dimensions | Versioned dimensional import preserves detail; legacy input still rejects duplicate |
| O05 | Foreign opening balance missing rate evidence | Indeterminate |
| O06 | Interrupted import | Resolve authoritative outcome before retry |
| S01 | Unknown suspense error | Review, no correction intent |
| S02 | Original amount 100, intended 120 | Evidence-based difference 20, not automatic doubling |
| S03 | Reversed debit and credit of 100 | Correct both sides using original evidence |
| S04 | Six-decimal amount | No implicit two-decimal truncation |
| S05 | Suspense simulation | No committed effect |
| I01 | Same item counted at two locations | Distinct approved identities |
| I02 | Same count revision replay | No duplicate financial effect |
| I03 | Surplus from omitted supplier invoice | Assess obligation and inventory, not automatic expense reversal |
| I04 | Missing cost evidence | No invented valuation |
| I05 | Unknown adjustment direction | Explicit refusal |
| E01 | Equivalent expense retry | Original authoritative receipt |
| E02 | Same reference different amount | Conflict |
| E03 | Unpaid expense | No cash effect |
| E04 | Paid expense with mismatched account mapping | Reject before submission |
| E05 | Capital expenditure submitted as expense | Apply recognition policy or review |
| E06 | Unknown commit outcome | Resolve original identity before retry |
