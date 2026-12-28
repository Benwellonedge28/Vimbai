## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet.

# Ownership

This file owns **streaming** for `internationalisation/transliteration`. Planned target `src/transliteration/streaming.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1118; no existing source is replaced.


Exact planned placement: [pinned master](../../INTERNATIONALISATION-DESIGN.md) at source line 1118; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Apply explicit streaming policy at admission; cancelled work releases resources and preserves confirmed progress.

Reconciliation rule: Incremental transliteration retains boundary context across chunks without silently losing source characters.

# Integration

```text
original text and a qualified profile
   ↓
streaming
   ↓
presentation, search and accessibility views
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid streaming inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): Split a synthetic ordinary text sequence at a chunk boundary and compare completed output with whole-input result under same edition.

Apply [I2](../../ACCEPTANCE-148.md#i2) once implemented. Assert streaming behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
