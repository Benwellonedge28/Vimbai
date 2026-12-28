# Tenancy: `src/tenancy`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Making sure an operation stays inside the organisation and Book it was allowed for. The rules are in `platform/tenancy/src/access.rs`; this folder asks and obeys.

## Files

| File | What it does |
| --- | --- |
| `tenancy_contract.rs` | The questions asked of Tenancy, and the answers accepted. |
| `verified_membership.rs` | Tenancy's answer: this person, this Book, this role, checked now. |
| `scope_validation.rs` | Builds a `VerifiedScope` from that answer. The only place that can. |
| `cross_organisation_operation.rs` | Two organisations take part. Each allows its own side. |
| `cross_book_operation.rs` | Several Books, such as a group report. Each is checked. |
| `authority_boundary.rs` | Stops a result from one Book reaching a reader of another. |
| `tenancy_verification.rs` | Checks after the run that every record touched was in scope. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `organisation_context.rs` | [`src/context/scope/organisation_scope.rs`](../context/mod.rs.md) |
| `book_context.rs` | [`src/context/scope/book_scope.rs`](../context/mod.rs.md) |

## Rules

- One check per Book. Permission on a parent gives nothing on a child unless Tenancy says so.
- Membership is checked again when delayed work starts, not only when it was asked for.
- Nothing is joined across Books by a shared name, email or number.

## Errors

`NotAMember`, `MembershipEnded`, `OtherOrganisationRefused`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TEN-01 | Access removed while the job waited | `MembershipEnded`; nothing done |
| TEN-02 | Five Books, one refused | The operation is refused, not run on four |
| TEN-03 | Two Books hold a customer with the same email | Never linked |
