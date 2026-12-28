## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate `vimbai_jurisdiction`. It holds references to places, not conclusions: whether a law or a tax applies is for the part that owns that rule. Its first user is the places a Book is in (`rust/crates/platform/books/src/configuration/places.rs`).

# Ownership

This file owns **lib** for `jurisdiction/src`. Planned target `src/lib.rs` appears in the [pinned design](../JURISDICTION-DESIGN.md) at source line 444; no existing source is replaced.

Exact planned placement: [pinned master](../JURISDICTION-DESIGN.md) at source line 444; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Expose typed, versioned reference resolution and errors; legal applicability remains with the responsible consumer. Export declared typed boundaries only; initialization must not load live providers or create business effects.

Reconciliation rule: Jurisdiction reference catalogue facade preserves exact source category identity and edition as descriptive metadata only. Named direct root contracts: `administrative/mod.rs`, `authorities/mod.rs`, `aviation/mod.rs`, `classification/mod.rs`, `compatibility/mod.rs`, `context/mod.rs`, `countries/mod.rs`, `custom/mod.rs`, `customary/mod.rs`, `definition/mod.rs`, `diagnostics/mod.rs`, `discovery/mod.rs`, `error.rs`, `extraterritorial/mod.rs`, `functional/mod.rs`, `geography/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `jurisdiction_types/mod.rs`, `legal_systems/mod.rs`, `lifecycle/mod.rs`, `localisation/mod.rs`, `maritime/mod.rs`, `political/mod.rs`, `provenance/mod.rs`, `recognition/mod.rs`, `regimes/mod.rs`, `registry/mod.rs`, `relationships/mod.rs`, `resolution/mod.rs`, `scope/mod.rs`, `special_jurisdictions/mod.rs`, `standards/mod.rs`, `supranational/mod.rs`, `temporal/mod.rs`, `territories/mod.rs`, `treaties/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
qualified application reference request
   ↓
lib
   ↓
specialist jurisdiction consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid lib inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by request scope and frozen reference revision. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: omit sensitive residence data from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `NoMatch`, `MissingContext`, `ReferenceUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `scope`, `referenceEdition`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two source entries named Region carry different qualified IDs and editions; read result preserves both without deciding legal applicability.

Apply [J0](../ACCEPTANCE-148.md#j0) once implemented. Assert lib behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
