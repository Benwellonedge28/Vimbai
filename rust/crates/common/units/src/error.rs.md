# error.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`UnitError`: every way a unit or a quantity can be wrong, each with a fixed code. It has only the kinds that something returns.

| Rule | Where it is tested |
| --- | --- |
| What can mean two units names both | `what_can_mean_two_things_is_not_chosen` in `registry/lookup.rs` |
| What cannot be turned into something else is refused by name | `what_measures_something_else_is_refused` in `conversion/engine.rs` |

# Ownership

This file owns **error** for `units/src`. Planned target `src/error.rs` appears in the [pinned design](../UNITS-DESIGN.md) at source line 369; no existing source is replaced.


Exact planned placement: [pinned master](../UNITS-DESIGN.md) at source line 369; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Expose typed measurement operations and stable diagnostic categories without widening Common's Money interface. Keep invalid input, unavailable editions, ambiguity and budget exhaustion separate; diagnostic evidence has stable reason and source references but not private inputs.

Reconciliation rule: Distinguish unknown unit reference from incompatible declared quantity kind.

# Integration

```text
qualified Common requests
   ↓
error
   ↓
measurement consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid error inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by request identity and registry revision. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded inputs and typed references. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedCapability`, `InvalidInput`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `registryRevision`, `kind`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): Two synthetic measurements fail respectively missing unit and incompatible unit family; retain distinct diagnostic categories.

Apply [U0](../ACCEPTANCE-148.md#u0) once implemented. Assert error behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
