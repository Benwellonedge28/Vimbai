# Calculations: `src/calculations`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

One door to every calculator. The arithmetic stays in the crates under `rust/crates/calculations` and in the domains that own it.

## Files

| File | What it does |
| --- | --- |
| `calculation_request.rs` | Calculator name and revision, typed inputs, and whether the answer will be kept. |
| `calculation_context.rs` | Which Book the inputs came from, if any. A stand-alone calculation needs no Book. |
| `calculation_result.rs` | The figure, the calculator's name and revision, the input hash, and any rounding the calculator reported. |
| `calculation_dispatch.rs` | Finds the calculator and runs it within its budget. |
| `calculator_registry.rs` | The single table of calculators, taken over from `calculators()` in `apps/api-server/src/lib.rs`. |
| `calculator_descriptor.rs` | Name, revision, inputs and their units, output, owner, and whether running it twice gives the same answer. |
| `calculator_catalogue.rs` | The list served at `/calculators`, read from the registry. |
| `realtime/npv.rs` | Net present value, through `vimbai_service_finance::discounting::quick_npv`. |
| `realtime/irr.rs` | Internal rate of return, through `vimbai_capital_valuation::irr::quick_irr_from_json`. |
| `realtime/depreciation.rs` | Depreciation schedule, through `vimbai_assets::depreciation::quick_depreciation`. |
| `realtime/amortisation.rs` | Loan paydown, through `vimbai_service_treasury::debt_management::quick_amortisation`. |
| `composition/calculation_plan.rs` | Several calculations where one feeds another. |
| `composition/dependent_calculations.rs` | Passes a result on with its unit and currency, refusing a mismatch. |
| `composition/scenario_execution.rs` | The same calculation over several sets of inputs, each labelled. |
| `composition/result_composition.rs` | Gathers results without adding figures of its own. |
| `execution/stateless.rs` | Inputs only. Nothing is read or saved. |
| `execution/book_scoped.rs` | Inputs read from a Book, with the checkpoint they were read at. |
| `execution/historical.rs` | Runs with inputs as they stood on a past date. |
| `execution/forecast.rs` | Marks the result as a forecast, so it cannot be mistaken for a recorded figure. |
| `execution/batch.rs` | Many requests through `execution/batch`. |
| `execution/streaming.rs` | Long schedules row by row. |
| `verification/calculator_conformance.rs` | Runs each calculator against its owner's published test cases. |
| `verification/representation_verification.rs` | Money in and out as decimal text. A floating-point amount is refused. |
| `verification/reproducibility.rs` | Runs twice and compares, for calculators that claim to be repeatable. |
| `compatibility/legacy_json.rs` | Keeps today's JSON shapes for `/calc` callers. |
| `compatibility/realtime_facade.rs` | Keeps `src/realtime.rs` and its four functions working, unchanged, over the new door. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- No formula in this folder. A reviewer should find no arithmetic on money here.
- The list and the runner read one table, so a calculator that is listed can be run.
- A result is a figure, not a posting. Turning it into one is a separate command with its own authority.
- An iterative calculator that does not settle says so. It never returns its last guess as the answer.

## Errors

`UnknownCalculator` (lists the known ones, as today), `InvalidInput(field)`, `UnitMismatch`, `DidNotConverge`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CAL-01 | The four existing functions, existing test inputs | Same answers as before |
| CAL-02 | Calculator registered | Appears in the list and runs |
| CAL-03 | USD result passed where ZWG is expected | `UnitMismatch` |
| CAL-04 | IRR for cash flows with no solution | `DidNotConverge` or the owner's refusal, not a number |
| CAL-05 | Amount sent as a JSON number with a fraction | Refused at the new door; accepted at the old one as today |
