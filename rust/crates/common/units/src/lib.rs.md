# lib.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The root of the crate. It declares the folders and holds no logic but the two helpers the tests share. Unsafe code is forbidden.

# Ownership

This file owns **lib** for `units/src`. Planned target `src/lib.rs` appears in the [pinned design](../UNITS-DESIGN.md) at source line 368; no existing source is replaced.

Exact planned placement: [pinned master](../UNITS-DESIGN.md) at source line 368; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Expose typed measurement operations and stable diagnostic categories without widening Common's Money interface. Export declared typed boundaries only; initialization must not load live providers or create business effects.

Reconciliation rule: Public measurement facade exposes only declared child boundaries and preserves existing Common Money independently from any measurement lookup; no provider initialization is implied by importing the crate. Exact direct child contracts: `categories/mod.rs`, `compatibility/mod.rs`, `conversion/mod.rs`, `custom/mod.rs`, `definition/mod.rs`, `derived/mod.rs`, `diagnostics/mod.rs`, `dimensions/mod.rs`, `discovery/mod.rs`, `error.rs`, `formatting/mod.rs`, `geography/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `localisation/mod.rs`, `measurement/mod.rs`, `numeric/mod.rs`, `packaging/mod.rs`, `parsing/mod.rs`, `precision/mod.rs`, `prefixes/mod.rs`, `provenance/mod.rs`, `quantities/mod.rs`, `ratios/mod.rs`, `registry/mod.rs`, `standards/mod.rs`, `systems/mod.rs`, `uncertainty/mod.rs`, `updates/mod.rs`, `validation/mod.rs`. Named direct root contracts: `categories/mod.rs`, `compatibility/mod.rs`, `conversion/mod.rs`, `custom/mod.rs`, `definition/mod.rs`, `derived/mod.rs`, `diagnostics/mod.rs`, `dimensions/mod.rs`, `discovery/mod.rs`, `error.rs`, `formatting/mod.rs`, `geography/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `localisation/mod.rs`, `measurement/mod.rs`, `numeric/mod.rs`, `packaging/mod.rs`, `parsing/mod.rs`, `precision/mod.rs`, `prefixes/mod.rs`, `provenance/mod.rs`, `quantities/mod.rs`, `ratios/mod.rs`, `registry/mod.rs`, `standards/mod.rs`, `systems/mod.rs`, `uncertainty/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
qualified Common requests
   ↓
lib
   ↓
measurement consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid lib inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by request identity and registry revision. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded inputs and typed references. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedCapability`, `InvalidInput`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `registryRevision`, `kind`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): An empty synthetic unit registry returns UnsupportedCapability for an unrecognized measurement kind; an unrelated exact Common Money value 12.340001 and its currency are unchanged, and an inert import performs no provider reads.

Apply [U0](../ACCEPTANCE-148.md#u0) once implemented. Assert lib behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
