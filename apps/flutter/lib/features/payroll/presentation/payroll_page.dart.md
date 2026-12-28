# File companion: payroll_page.dart

## As built, 2026-12-26

| Rule | Where tested, in [payroll_test.dart](../../../../test/features/payroll/payroll_test.dart) |
| --- | --- |
| Nothing is taken off that nobody entered. The page has no rate and says so | `nothing is taken off that nobody entered` |
| An empty box is not sent. A typed 0 is, because it exempts somebody from a line for everybody | `what is entered for everybody and for one person is sent` |
| The figures posted are the figures shown. After a change the run must be worked out again | `a figure changed since cannot be posted until worked out again` |
| Working a run out again changes that run. It never opens a second | the same test, and `a request repeated after its answer was lost finds the same run` |
| A run can be left and opened later. Lines the form has no box for are shown and sent back as they were | `a run kept from before is opened with everything it held` |
| Posting asks first, then approves and posts. A refusal says why and leaves the run to try again | `the figures shown are approved and posted, once asked`, `a posting the books refuse…` |
| A month can start from the last regular run of the month before | `a month can start from the one before` |

**Limits.** Income tax is an amount per person, because tax bands are not built yet. One person approves and posts in one step; a second person's
approval is not offered here. A line the form has no box for can be kept but not edited.

**Exact source:** [apps/flutter/lib/features/payroll/presentation/payroll_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payroll/presentation/payroll_page.dart)

**Git blob:** `1535daf56207c58d2d4e36b9775211d23ef1f2eb` · 17876 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Reviewing a preview and posting are separate UI actions; canceling preview cannot issue owner write.

## Proposed acceptance (NotRun)

Preview a synthetic approved-hours run and dismiss confirmation then assert zero calls to postRun. Confirm once separately and preserve exact run and request identity without implicit repeat.
