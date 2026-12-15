# Batch 065 — proposed unexecuted regression scenarios

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 065-01 | Reversal retry | 1000 less 500 reversal, repeat same identity | 500 both times; one reversal receipt |
| 065-02 | Conflicting retry | same reversal identity different amount | conflict; unchanged balance |
| 065-03 | Concurrent reversal | two requests reverse same committed effect | at most one financial reversal |
| 065-04 | Draft void | uncommitted receipt 500 | no committed balance movement |
| 065-05 | Unknown commit | timeout after reversal commit | lookup original receipt before retry |
| 065-06 | Exact FX | GBP100 at USD1.35 | USD135 with rate evidence |
| 065-07 | Missing FX | GBP100 no rate | indeterminate; no posting |
| 065-08 | Pending summary | opening100 posted+500 −200 pending+900 | 400 committed; pending separately |
| 065-09 | Reconciliation draft | book400 adjusted1030 | in progress; residual630 |
| 065-10 | Reconciliation certification | unresolved630 without approval | refuse certification |
| 065-11 | Reconciliation atomicity | failure linking evidence | no completed status |
| 065-12 | Rent compatibility | cash rent40 | expense debit40 cash credit40 |
| 065-13 | Sales compatibility | cash sale500 | cash debit500 revenue credit500 if recognition established |
| 065-14 | Rehearsal | same rent40 preview | no writes; proposed effects |
| 065-15 | Stale rehearsal | policy revision changes after preview | re-evaluate before commit |
| 065-16 | Compound fact | cash120 includes revenue100 tax liability20 | balanced three lines where agency policy applies |
| 065-17 | Noncash fact | recognised expense50 unpaid | expense debit50 liability credit50 |
| 065-18 | Ambiguous fact | two matching counterparties | explicit ambiguity; no posting |
| 065-19 | Noncontiguous closure | November closed October open | October remains eligible; no false earliest date |
| 065-20 | Year rollover | December closed | next interval January of next year |
| 065-21 | Invalid date | 2026-13-01 | reject before period lookup |
| 065-22 | Reopen history | November closed then authorised reopen | original journal unchanged; decision history retained |
| 065-23 | Close race | posting and closing same interval concurrently | consistent revision-checked outcome |
| 065-24 | Continuous reporting | open interval with committed entries | report available without closing |
