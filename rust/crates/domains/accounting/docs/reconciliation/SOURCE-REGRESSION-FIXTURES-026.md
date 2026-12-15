# Regression fixtures 026
Design-only scenarios; not executed. All cases require scoped evidence and explicit policy revision.

| ID | Input | Expected |
|---|---|---|
| REV01 | Total 100, standalone 60 and missing standalone with retained price 40 | Reject incomplete basis or use approved complete estimate; allocated sum exactly 100 |
| REV02 | Three equal obligations, total 100 | Explicit residual rule conserves total |
| REV03 | Zero recognition request | No financial effect; never implicit full recognition |
| REV04 | Negative request | Explicit correction path or rejection |
| REV05 | Repeated satisfaction evidence | One committed effect |
| REV06 | Earned revenue with conditional right | Select contract asset or receivable from policy and evidence |
| ACC01 | Service interval crossing month boundary | As-of recognition follows approved interval |
| ACC02 | 1000 split into 12 releases | Exact sum 1000 |
| ACC03 | Invoice replaces estimate | No double expense; trace reversal |
| ACC04 | Tax applicable to accrual under approved rule | Use Taxation evidence; no universal default |
| DEP01 | 1001 assets | Complete results or explicit incomplete status |
| DEP02 | Repeated schedule revision | No duplicate charge; correction linked |
| DEP03 | Fully depreciated asset still in service | No automatic disposal |
| DEP04 | Expense and accumulated account identical | Reject |
| BAD01 | Two different invoices same debtor/day | Distinct valid write-offs |
| BAD02 | Same obligation and decision retried | Same authoritative outcome |
| BAD03 | Write-off exceeds outstanding balance | Reject |
| BAD04 | Existing allowance covers loss | Apply approved allowance treatment; no double expense |
| BAD05 | Commit succeeds but evidence write interrupted | Resolve receipt and recover evidence without reposting |
