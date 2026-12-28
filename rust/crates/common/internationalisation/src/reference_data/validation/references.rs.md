## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: no CLDR data is bundled; the four languages held are Vimbai's own table until the source is chosen.

# Ownership

This file owns **references** for `internationalisation/reference_data/validation`. Planned target `src/reference_data/validation/references.rs` appears in the [pinned design](../../../INTERNATIONALISATION-DESIGN.md) at source line 1774; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Check references without effects; identify the rejected element, compatible edition and reason before promotion.

Cross-record validation resolves references inside the candidate edition, never against an identically named row from the active edition.

# Integration

```text
governed datasets and repeatable fixtures
   ↓
references
   ↓
historical and offline presentation readers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid references inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Active edition 3 has region R; candidate edition 4 references R but omits its row. Validation rejects edition 4 and a reader pinned to 3 still resolves R.

Apply [I5](../../../ACCEPTANCE-148.md#i5) once implemented. Assert references behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
