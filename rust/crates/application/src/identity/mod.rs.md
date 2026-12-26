# Identity: `src/identity`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Turning evidence of who someone is into something an operation can rely on. Sign-in belongs to `platform/identity`; knowing the customer to `domains/identity`.

## Files

| File | What it does |
| --- | --- |
| `authenticated_subject.rs` | The person or service that signed in: id, session and strength of sign-in. |
| `platform_identity_binding.rs` | Reads that from the platform's verified session. |
| `domain_identity_binding.rs` | The checked real-world identity, when an operation needs it. |
| `economic_identity_reference.rs` | A customer, supplier or employee. Not the same as a user. |
| `service_identity_binding.rs` | Another program acting under its own name. |
| `automation_identity_binding.rs` | A rule acting, and the person who owns the rule. |
| `identity_evidence.rs` | How it was proved, when, and until when that holds. |
| `identity_verification.rs` | Checks the evidence covers this operation. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- User, customer and employee are three things, even when they are one human being. Linking them is recorded.
- A second factor counts only if checked within the time the operation asks for.
- A rule never borrows the identity of whoever is signed in. It acts as the rule, under its owner's authority.
- Tokens and secrets never enter this folder. Only the verified result does.

## Errors

`NotAuthenticated`, `StepUpRequired`, `IdentityNotVerified`, `SessionEnded`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| IDN-01 | Rule posts at night | Recorded as the rule, with its owner |
| IDN-02 | Session ended while work ran | Next protected step refused |
| IDN-03 | Operation needs a fresh second factor; the last was two hours ago | `StepUpRequired` |
