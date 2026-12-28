# Property: `src/commercial/property`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Land and buildings held, let or sold. Values and leases belong to `domains/assets`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `property_reference_binding.rs` | The property and its title. |
| `lease_binding.rs` | Who occupies it, on what terms. |
| `rental_recognition.rs` | Rent for each period, whether paid or not. |
| `maintenance_binding.rs` | Repairs, and who should pay for them. |
| `property_valuation_binding.rs` | A valuation, its date and valuer. |
| `property_disposal_binding.rs` | A sale, through `financial/assets/disposal.rs`. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Rent is recognised by the period it covers. Rent paid ahead is owed until then.
- A tenant's deposit is a debt to the tenant, not income.
- An improvement adds to the property and a repair is a cost. Accounting decides which.

## Errors

`LeaseNotInForce(date)`, `DepositExceedsHeld`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PRP-01 | Three months paid in advance | One month's rent recognised each month |
| PRP-02 | Deposit received | A liability; no income |
| PRP-03 | Rent asked for after the lease ended | `LeaseNotInForce` |
