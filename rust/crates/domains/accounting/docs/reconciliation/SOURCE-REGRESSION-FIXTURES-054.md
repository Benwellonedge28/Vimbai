# Batch 054 regression specifications (not executed)

| ID | Input / condition | Expected |
|---|---|---|
| R054-01 | Empty findings page with successor | Continue traversal |
| R054-02 | Unsupported receipt store | Explicit unsupported outcome |
| R054-03 | Missing original journal | Refuse preview |
| R054-04 | Ambiguous cash candidate | Review, no restoration |
| R054-05 | Posted reversal | Block automatic restoration |
| R054-06 | Changed journal after preview | Reject stale approval |
| R054-07 | Changed cash evidence | Reject stale approval |
| R054-08 | Changed schedule after preview | Require new approval |
| R054-09 | Concurrent restore same identity | One metadata record, no repost |
| R054-10 | Distinct payment and coverage dates | Preserve both |
| R054-11 | Non-cent precision schedule | Apply declared precision policy |
| R054-12 | Zero allocation interval | Policy-defined no-op, no invented cost |
| R054-13 | 10001 posted cash rows | Complete paginated snapshot |
| R054-14 | Equal amount unrelated dates and references | Proposed only |
| R054-15 | Two equally ranked candidates | Ambiguous, no automatic confirmation |
| R054-16 | One entry matched twice | Reject duplicate consumption |
| R054-17 | Statement interval excludes older entries | Use correct interval opening |
| R054-18 | Zero residual with wrong pairings | Not certified |
| R054-19 | Pending cash movement | Exclude from committed totals |
| R054-20 | Different currency same amount | No match without conversion evidence |
| R054-21 | Foreign total 1000 rate 25.5 | Preserve original and carried 25500 |
| R054-22 | Missing foreign rate | Refuse conversion |
| R054-23 | Same currency malformed or zero rate | Explicit validation error |
| R054-24 | Same currency nonunit rate | Refuse inconsistent rate |
