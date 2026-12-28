# Organisational use cases: `src/organisational`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Running the organisation itself. One page covers all seven subfolders.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `organisations/organisation_creation.rs` | Open an organisation with its first owner, through `platform/tenancy/src/organisation.rs`. |
| `organisations/organisation_configuration.rs` | Change its settings, keeping earlier revisions. |
| `organisations/membership_binding.rs` | Add, change or remove a member. |
| `organisations/organisation_lifecycle_binding.rs` | Suspend or close it. Its Books are dealt with first. |
| `governance/resolution_binding.rs` | A decision by a board or meeting. |
| `governance/approval_coordination.rs` | Collect the votes or signatures the rules ask for. |
| `governance/delegation_binding.rs` | One person acts for another, within limits and until a date. |
| `governance/governance_evidence.rs` | Minutes, votes and attendance. |
| `human_resources/employment_binding.rs` | Start, change or end employment. |
| `human_resources/attendance_binding.rs` | Record attendance. Payroll reads only what was approved. |
| `human_resources/leave_binding.rs` | Ask for, approve and count leave. |
| `human_resources/payroll_binding.rs` | Tell Payroll that something affecting pay has changed. |
| `human_resources/employment_completion.rs` | Leaving: final pay, leave owed, equipment back, access removed. |
| `nonprofit/donation_recognition.rs` | A gift, with any conditions, through `domains/npo`. |
| `nonprofit/grant_coordination.rs` | A grant from agreement to final report. |
| `nonprofit/restricted_fund_binding.rs` | Money that may be spent on one purpose only. |
| `nonprofit/grant_reporting.rs` | What was spent against what the giver agreed to. |
| `partnerships/partner_reference_binding.rs` | The partners and the agreement in force. |
| `partnerships/contribution_coordination.rs` | A partner puts in money or assets, through `equity`. |
| `partnerships/distribution_coordination.rs` | Share profit by the agreement, then pay it. |
| `compliance/obligation_binding.rs` | A duty and its due date, through `domains/compliance`. |
| `compliance/evidence_collection.rs` | Gather proof that it was met. |
| `compliance/submission_coordination.rs` | Send a filing and keep the answer. |
| `compliance/compliance_completion.rs` | Met with evidence, or overdue and by how long. |
| `audit/audit_request_binding.rs` | What the auditor asked for, and until when. |
| `audit/evidence_coordination.rs` | Give read access to exactly that. |
| `audit/finding_binding.rs` | A finding, through `domains/audit/src/engagement.rs`. |
| `audit/corrective_operation.rs` | What was done about it. |
| `audit/audit_completion.rs` | Every finding answered or accepted. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- An organisation always has at least one owner. Removing the last is refused.
- Removing a member stops access at once. Work they recorded stays, under their name.
- Restricted money cannot be spent on another purpose, even if the bank balance would allow it.
- Partners' shares follow the agreement in force on each day. A change in June splits the year.
- An auditor reads. Audit access never allows a change, and it ends by itself.
- `domains/human_resources` has no code, so its use cases answer `CapabilityUnavailable`.

## Errors

`LastOwner`, `DelegationExpired`, `QuorumNotMet`, `RestrictedFund(purpose)`, `OutsideAuditScope`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ORG-01 | Remove the only owner | `LastOwner` |
| ORG-02 | School-building gift used for salaries | `RestrictedFund` |
| ORG-03 | Partner joins on 1 July | Two sharing periods in the year |
| ORG-04 | Auditor opens a Book outside the request | `OutsideAuditScope` |
| ORG-05 | Delegation ended yesterday | `DelegationExpired` |
