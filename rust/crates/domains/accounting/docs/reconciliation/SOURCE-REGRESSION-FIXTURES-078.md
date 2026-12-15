# Regression specifications 078 (unexecuted)

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 078-01 | Missing cash statement | No matching statement | NotFound, not zero statement |
| 078-02 | Large cash | Opening 0.01 plus 12345678901234.56 | 12345678901234.57 exact |
| 078-03 | Corrupt activity | Malformed stored JSON | Integrity error |
| 078-04 | Cash mismatch | Lines total 50, stored net 60 | Reject certification |
| 078-05 | Snapshot mismatch | Opening and closing from different revisions | Reject or reconcile explicitly |
| 078-06 | History pagination | 501 statements | All accessible with stable cursor |
| 078-07 | Depreciation retry | Same committed occurrence | Original receipt, no new journal |
| 078-08 | Changed account | Retry with different expense account | Conflict |
| 078-09 | Missing journal | Register links absent journal | Needs review |
| 078-10 | Tampered stamp | Journal stamp invalid | No verified posting |
| 078-11 | Wrong date | Journal date differs from bound occurrence | Conflict |
| 078-12 | Precision | Amount exceeds declared wire scale | Explicit precision error or approved rounding before intent |
| 078-13 | Concurrent depreciation | Two writers same occurrence | One committed effect |
| 078-14 | Unknown outcome | Timeout after submission | Resolve authoritative receipt before retry |
| 078-15 | Partial batch | First row committed, second fails | Return durable progress and resume second |
| 078-16 | Legacy interruption | Journal committed before register update | Recover link without repost |
| 078-17 | Component depreciation | Two components same asset and interval | Distinct scoped occurrences |
| 078-18 | Capitalized depreciation | Eligible production use | Policy-selected asset treatment, not automatic expense |
| 078-19 | Stock shortage | Verified loss 180 | Dr applicable loss 180 Cr inventory 180 |
| 078-20 | Recovered stock | Verified recovery 60 of original loss | Policy-bound correction linked to original |
| 078-21 | Independent counts | Two counts same item/day at different locations | Distinct identities |
| 078-22 | Repeated count | Same count event submitted twice | One financial effect |
| 078-23 | Stock interruption | Journal committed, metadata write fails | Recover receipt without duplicate |
| 078-24 | Unknown stock value | Quantity known, cost evidence missing | Indeterminate; no fabricated amount |
