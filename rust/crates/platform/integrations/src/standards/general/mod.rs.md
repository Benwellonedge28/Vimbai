# Ownership

This file owns the standards / general module surface contract for Integrations `standards/general`. The planned target `src/standards/general/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 926.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:926](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L926).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `csv/`, `json/`, `parquet/`, `spreadsheet_binding/`, `xml/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** The general representation catalogue facade exposes exactly json/mod.rs, xml/mod.rs, csv/mod.rs, parquet/mod.rs and spreadsheet_binding/mod.rs, necessary proposed entries at master lines 927–931. A source artifact, declared representation/schema reference, coverage and supplied extraction/review evidence retain separate identity and status; family labels are not parser outcomes or conformance. Missing source evidence is not a valid empty input. Direct owner-local child contracts: `csv/mod.rs.md`, `json/mod.rs.md`, `parquet/mod.rs.md`, `spreadsheet_binding/mod.rs.md`, `xml/mod.rs.md`.

# Integration

```text
authorized source documents and mapping edition
   ↓
standards / general module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible standards / general module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic J1 JSON refers to schema V1; X1 XML shares schema label but distinct family; C1 CSV has incomplete coverage; P1 Parquet has a distinct artifact set; S1 spreadsheet extraction has checked zero and unknown cell. Preserve family, scope and unknown evidence without parsing, inferring schema, filling values or updating owners.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i02`. This is design qualification only; execution and owner acceptance remain NotRun.
