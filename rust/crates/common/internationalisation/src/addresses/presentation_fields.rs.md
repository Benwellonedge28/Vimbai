## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: addresses are shown as given.

# Ownership

This file owns **presentation fields** for `internationalisation/addresses`. Planned target `src/addresses/presentation_fields.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1666; no existing source is replaced.


Exact planned placement: [pinned master](../../INTERNATIONALISATION-DESIGN.md) at source line 1666; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Render user-supplied presentation fields without guessing missing parts, asserting a legal name, geocoding or silently changing the underlying record. Keep presentation fields separate from canonical identity, retaining profile edition, input origin and ambiguity.

Reconciliation rule: Address display projection must retain source field roles and not infer omitted components from locale.

# Integration

```text
supplied values and validated language resources
   ↓
presentation fields
   ↓
localized document or user interface
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid presentation fields inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): A synthetic address has line field L and omitted region; format keeps L and marks region absent.

Apply [I4](../../ACCEPTANCE-148.md#i4) once implemented. Assert presentation fields behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
