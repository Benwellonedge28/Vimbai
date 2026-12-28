# Privacy: `src/privacy`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Showing, keeping and sending no more personal information than needed. The rules belong to Compliance and Security.

## Files

| File | What it does |
| --- | --- |
| `data_minimization.rs` | Each use case lists the fields it needs. Others are not read. |
| `classification_binding.rs` | How private a field is, from its owner. |
| `disclosure_binding.rs` | Who may see it, and for what purpose. |
| `redaction_binding.rs` | Takes out what the reader may not see, and says it did. |
| `retention_binding.rs` | When personal data must go, and what the law says must stay. |
| `sensitive_context.rs` | Marks an operation that touches health, pay or identity papers. |
| `privacy_verification.rs` | Checks logs, events and exports for fields that should not be there. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A ledger entry cannot be deleted. Keep names outside it, by reference, so that a person can be forgotten without breaking the books.
- A request to delete is answered with what was removed and what must be kept, and why.
- A field without a classification is treated as private.

## Errors

`PurposeNotAllowed`, `MustBeKept(reason, until)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRV-01 | Customer asks to be forgotten | Name and contact gone; entries and chain unchanged |
| PRV-02 | New field with no classification | Treated as private |
| PRV-03 | Search the logs after a pay run | No names or amounts |
