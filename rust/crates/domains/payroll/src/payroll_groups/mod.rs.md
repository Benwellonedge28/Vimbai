# Payroll groups: `src/payroll_groups`

Not built. Every test is **NotRun**. This page specifies every file in the folder. Governed by [the master design](../../PAYROLL-DESIGN.md), section 25.

## Purpose and scope

People who are paid together, on the same days and the same terms, so a month's run does not have to be typed again. A group is about paying. Teams and
departments belong to Human Resources and Departmental.

## Files

| File | What it does |
| --- | --- |
| `mod.rs` | Declares the files. No logic. |
| `aggregate.rs` | A group: name, schedule, standing items, and the dates it applies. |
| `registry.rs` | Keep, find and list groups. A group that has paid somebody is closed, never deleted. |
| `membership_references.rs` | Who is in the group from which day to which day. Points at a person; holds no personal details. |
| `calculation_profile.rs` | The group's standing items, in the form a run takes as `for_everyone`. |
| `currency_context.rs` | The money the group is paid in. Only the Book's own money until multi-currency pay is built. |
| `jurisdiction_context.rs` | Which country's rules the group's items follow. A label for finding the right table, never a rate. |
| `processing_schedule.rs` | Which calendar the group follows. |
| `validation.rs` | The rules below. |

## Rules

- Opening a run from a group copies the items and people into the run. A later change to the group does not reach a run already opened.
- A person may be in two groups. The rule that nobody has two regular runs for one month still decides who is paid where.
- A change to a standing item has a first day. The items of an earlier month are the ones that applied then.
- A rate comes from the owner of the Book or from Taxation. The group stores which, and the day it was stated.

## Errors

`GroupNotFound`, `GroupClosed(date)`, `MemberOverlaps(person, dates)`, `NoItemsFor(date)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| GRP-01 | Pension goes from 5 to 6 percent on 1 December; November's run is opened on 3 December | 5 percent |
| GRP-02 | Someone leaves the group on 15 November | On November's run, and not on December's |
| GRP-03 | A group's item is changed while its run is a draft | The draft keeps its figures and shows that the group has moved on |
| GRP-04 | Delete a group that has paid somebody | Refused; it can be closed |
