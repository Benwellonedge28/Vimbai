## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: sorting by language waits for the Unicode choice; no financial order depends on it.

# Ownership

This file owns **collation / versioning public surface** for `internationalisation/collation/versioning`. Planned target `src/collation/versioning/mod.rs` appears in the [pinned design](../../../INTERNATIONALISATION-DESIGN.md) at source line 1074; no existing source is replaced.

Exact planned placement: [pinned master](../../../INTERNATIONALISATION-DESIGN.md) at source line 1074; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Export the declared local interfaces: `compatibility.rs`, `key_version.rs`. Imports are inert.

Reconciliation rule: Collation-version composition retains dataset edition and comparison result grade independently of label text. Direct child contracts: `compatibility.rs`, `key_version.rs`.

# Integration

```text
original text and a qualified profile
   ↓
collation / versioning public surface
   ↓
presentation, search and accessibility views
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid collation / versioning public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two comparison outputs have same order under editions V1 and V2; preserve edition tags and no implied compatibility.

Apply [I2](../../../ACCEPTANCE-148.md#i2) once implemented. Assert collation / versioning public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
