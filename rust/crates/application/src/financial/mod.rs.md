# Financial use cases: `src/financial`

`mod.rs` exists and declares `payroll`. The other folders are design only and every test is **NotRun**. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Entry point for the financial folders.

## Rules

- Register the use cases of each folder below, in the order the master lists them. Each folder has its own page.
- Folders do not call each other's private code. A sale that needs a receivable calls the use case in `receivables`.
- Only `ledger/posting_coordination.rs` hands anything to the ledger. Every other folder reaches it through Accounting.

## Errors

None of its own.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| FIN-01 | Search the financial folders for ledger port use | Found only in `ledger/` |
