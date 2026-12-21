# Ownership

This file owns **error** for `jurisdiction/src`. Planned target `src/error.rs` appears in the [pinned design](../JURISDICTION-DESIGN.md) at source line 445; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Expose typed, versioned reference resolution and errors; legal applicability remains with the responsible consumer. Keep invalid input, unavailable editions, ambiguity and budget exhaustion separate; diagnostic evidence has stable reason and source references but not private inputs.

An unresolved edition is a typed reference failure, distinct from an empty qualified candidate set.

# Integration

```text
qualified application reference request
   ↓
error
   ↓
specialist jurisdiction consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid error inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by request scope and frozen reference revision. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: omit sensitive residence data from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `NoMatch`, `MissingContext`, `ReferenceUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `requestId`, `scope`, `referenceEdition`, `result`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Query for unknown edition E9 returns Unresolved rather than an empty result or inferred compliance decision.

Apply [J0](../ACCEPTANCE-148.md#j0) once implemented. Assert error behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
