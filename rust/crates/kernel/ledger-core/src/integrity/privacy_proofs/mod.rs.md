# integrity/privacy_proofs: proving a fact without showing the records

## As built, 2027-01-01

Privacy-preserving proofs. Only the statement of a claim is built; proving needs an approved provider, which there is not.

## The design

Design only and a **future extension**: do not build it until an external proof provider and a reviewed statement are approved.
Offline accounting must never depend on it. Every test is **NotRun**. Parent: [integrity](../mod.rs.md).

## Purpose and scope

Support a claim such as "the total of this committed history is at least X" without revealing entries. Vimbai writes no
cryptographic proof system of its own. This module says exactly what is being claimed and ties it to a real commitment; an
approved provider produces and checks the proof itself.

## Files

| File | Responsibility | Needs first |
| --- | --- | --- |
| `mod.rs` | Declarations only | none |
| `statement.rs` | A closed, versioned list of allowed claims, with scope, currency, cut-off and exact meaning. No free text | `foundation/scope.rs`, `foundation/versions.rs` |
| `public_inputs.rs` | Everything the reader will see. Anything not listed is treated as private, and a proof that reveals more is refused | `statement.rs`, `integrity/commitment.rs` |
| `commitment_binding.rs` | Tie the claim to one commitment, so it cannot be reused for another Book or date | `public_inputs.rs`, `integrity/commitment.rs` |
| `provider_contract.rs` | What a provider must return: its identity and version, the proof system, the statement, the public inputs and its result | `statement.rs`, `public_inputs.rs` |
| `verification.rs` | Check that the provider's evidence matches the statement and commitment | `provider_contract.rs`, `commitment_binding.rs` |

## Rules

- With no approved provider the only result is `Unsupported`. There is no fallback and no simulated success (LC-047).
- A plain digest is not a privacy proof: small amounts can be guessed and hashed.
- A narrow claim can still reveal a figure. A claim over a single entry, or a range one unit wide, is refused.
- The result repeats the claim and states what it does not show, including whether the history is complete.

Errors: `Unsupported`, `StatementNotAllowed`, `BindingMismatch`, `DisclosureTooWide`, `ProviderRejected`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRV-01 | No provider configured | `Unsupported` |
| PRV-02 | Valid proof reused for another Book or cut-off | `BindingMismatch` |
| PRV-03 | Public input the statement does not list | `DisclosureTooWide` |
| PRV-04 | Range claim one unit wide | `StatementNotAllowed` |
| PRV-05 | Provider version not on the approved list | `Unsupported` |
