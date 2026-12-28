# Projects: `src/commercial/projects`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Work with a start, an end, a budget and a customer or a purpose. The owner is `domains/projects`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `project_initialization.rs` | Open the project with its scope and dates. |
| `project_budget_binding.rs` | Its budget, through `budgeting`. |
| `project_cost_binding.rs` | Costs that name the project, from posted entries. |
| `resource_binding.rs` | People and equipment assigned. |
| `milestone_binding.rs` | Points reached, with evidence. |
| `progress_certificate.rs` | An agreed statement of work done, including any amount held back. |
| `project_invoice_binding.rs` | Invoice for a certificate or milestone. |
| `project_completion.rs` | Work accepted, costs in, amounts held back released. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- An amount held back is owed but not yet due. It is shown apart from overdue debt.
- Certificates are cumulative. Each one invoices the increase since the last.
- Closing a project stops new costs. It does not remove old ones.

## Errors

`ProjectClosed`, `CertificateNotAgreed`, `ExceedsContract`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRJ-01 | Certificates of 40,000 then 65,000 | Second invoices 25,000 |
| PRJ-02 | 5% held back | Shown as not yet due |
| PRJ-03 | Cost sent to a closed project | `ProjectClosed` |
