# Federation: `src/federation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Separate installations working together, each keeping its own books.

## Files

| File | What it does |
| --- | --- |
| `federation_context.rs` | Which installations, and under what agreement. |
| `deployment_reference.rs` | One installation, its keys and its address. |
| `federated_operation.rs` | Something both take part in, such as an invoice one sends and the other receives. |
| `federated_authority_binding.rs` | What the other side is allowed to ask of us. |
| `exchange/document_exchange.rs` | Send a document to another installation. Outside parties go through `documents/distribution`. |
| `exchange/operation_exchange.rs` | Ask the other side to do something. It decides. |
| `exchange/evidence_exchange.rs` | Swap signed proof. |
| `exchange/outcome_exchange.rs` | Say how our part ended. |
| `coordination/participant_coordination.rs` | Each side's steps, in order. |
| `coordination/cross_deployment_operation.rs` | The shared id, and each side's own id. |
| `coordination/completion_verification.rs` | Finished when both sides say so, with proof. |
| `recovery/disconnected_participant.rs` | The other side is away. Our books carry on. |
| `recovery/federated_reconciliation.rs` | Our record against theirs. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Nobody writes in another installation's ledger. They ask, and the other side records it in its own way.
- What arrives is a claim with a signature. It is checked as strictly as input from a stranger.
- Only what the agreement names is sent.
- One side stopping, or being hostile, must not stop the other.

## Errors

`NotInAgreement`, `SignatureInvalid`, `OtherSideRefused(reason)`, `OtherSideAway`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| FED-01 | We issue an invoice, they refuse it | Ours stands, marked disputed |
| FED-02 | Same message delivered twice | One effect |
| FED-03 | Message asks to post in our ledger | `NotInAgreement` |
| FED-04 | Other side away for a week | Our work goes on; exchange resumes |
