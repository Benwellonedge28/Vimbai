# Entitlements: `src/entitlements`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Whether the plan includes a feature. `platform/monetization` decides and has no code yet.

## Files

| File | What it does |
| --- | --- |
| `entitlement_context.rs` | Which Book or organisation, and which capability. |
| `capability_entitlement_binding.rs` | Whether the capability is included. |
| `book_entitlement_binding.rs` | Limits on this Book, and how much is used. |
| `entitlement_verification.rs` | Ask just before the act, not only when the screen opened. |
| `entitlement_expiration.rs` | What happens when a plan ends. |
| `entitlement_outcome.rs` | `Included`, `NotIncluded`, `LimitReached`, `Unknown`. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- No price, plan name or trial length in this crate (APP-047).
- When a plan ends, a person can still read and export everything they recorded. Their books are theirs.
- A plan is not a permission, and a permission is not a plan. Both are asked.
- While Monetization has no code, every built capability is `Included`. That is one setting in one place.
- `Unknown` lets work already begun finish. It does not let new paid work start.

## Errors

`NotIncluded(capability)`, `LimitReached(limit)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ENT-01 | Plan ended | Reading and export work; new entries follow the plan's rule |
| ENT-02 | Plan service unreachable during a pay run | The run finishes |
| ENT-03 | Owner without the paid feature | `NotIncluded`, not "forbidden" |
