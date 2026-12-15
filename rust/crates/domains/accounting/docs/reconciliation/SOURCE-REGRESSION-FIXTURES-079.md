# Batch 079 — 24 unexecuted regression specifications

| ID | Area | Input / condition | Expected |
|---|---|---|---|
| 079-01 | Depreciation | Legacy nonempty link points to missing journal | Needs review; no duplicate posting |
| 079-02 | Depreciation | Link points to another book | Reject scope mismatch |
| 079-03 | Depreciation | Charge 0.000001 committed | Exact batch total retains six decimals |
| 079-04 | Depreciation | Two rows 1.25 and 2.75, first already committed | New total 2.75; committed aggregate 4.00 |
| 079-05 | Depreciation | Timeout after commit | Resolve same receipt before retry |
| 079-06 | Depreciation | Closed period after original commit | Return verified prior outcome without new effect |
| 079-07 | Depreciation | 5001 posted rows | Complete paginated result or explicit incomplete status |
| 079-08 | Depreciation | Second row fails after first commits | Return first receipt and stable resume cursor |
| 079-09 | Inventory | Missing item identity | Reject final posting |
| 079-10 | Inventory | Direction sideways | Reject invalid fact |
| 079-11 | Inventory | Verified count with zero financial effect | Evidence-only outcome, no journal |
| 079-12 | Inventory | Closed effective period | Require authorised adjustment route |
| 079-13 | Inventory | Two different counts same item and date | Distinct occurrence identities |
| 079-14 | Inventory | Same count retried after rename | Original outcome, no duplicate |
| 079-15 | Inventory | Two items share display name | Separate stable identities |
| 079-16 | Inventory | Search cement case-insensitively | Matching authorised history only |
| 079-17 | Payroll | Gross 100, verified deductions 100 | Zero net allowed subject to applicable rules |
| 079-18 | Payroll | Gross 100, deductions 101 without approved correction | Reject inconsistent facts |
| 079-19 | Payroll | New jurisdiction-specific deduction type | Resolve declared obligation without code dispatch |
| 079-20 | Payroll | Weekly interval | Recognise approved effective interval |
| 079-21 | Payroll | Two matching liability names | Require explicit role resolution |
| 079-22 | Payroll | Gross 100, deductions 20, employer contribution 10 | Debits 110; liabilities 80 net and 30 obligations |
| 079-23 | Payroll | Same run retried with changed amount | Identity conflict; no duplicate |
| 079-24 | Payroll | Employer contribution combined with wages by approved policy | Preserve total expense and separate obligation evidence |
