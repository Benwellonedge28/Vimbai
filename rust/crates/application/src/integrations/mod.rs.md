# Outside services: `src/integrations`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Working with banks, tax offices and other providers through `platform/integrations`.

## Files

| File | What it does |
| --- | --- |
| `integration_contract.rs` | What an outside service can be asked, whichever provider it is. |
| `external_operation.rs` | One request to one provider. |
| `external_operation_context.rs` | Provider, account and time limit. Refers to a credential; never holds one. |
| `external_reference.rs` | The provider's own number for it. |
| `submission/submission_coordination.rs` | Save the intention, send, save the answer. |
| `submission/submission_identity.rs` | The id sent to the provider, so a repeat is recognised where it supports that. |
| `submission/submission_outcome.rs` | `Accepted`, `Refused`, `Received` (working on it) or `Unknown`. |
| `reception/external_observation.rs` | Something the provider told us. |
| `reception/external_evidence_binding.rs` | The message as received, with proof of who sent it. |
| `reception/incoming_operation.rs` | Turns it into a command, if we asked for that kind. |
| `reconciliation/external_outcome_resolution.rs` | Ask the provider what became of our request. |
| `reconciliation/external_operation_recovery.rs` | After a crash: ask first, send again only if it was never received. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- "Received" is not "accepted", and "accepted" is not "paid".
- If a provider cannot recognise repeats, an unclear request is never repeated by itself. A person decides.
- An incoming message is checked for its sender before any of it is used.
- A provider's names and codes stay in the integration. Use cases see the general form.

## Errors

`ProviderUnavailable`, `ProviderRefused(reason)`, `OutcomeUnknown`, `SenderNotVerified`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| EXT-01 | Time-out after sending a tax return | `OutcomeUnknown`, then asked |
| EXT-02 | Message with a wrong signature | Kept as evidence; no effect |
| EXT-03 | Same message ten times | One effect |
| EXT-04 | Provider changed for another | No use case changes |
