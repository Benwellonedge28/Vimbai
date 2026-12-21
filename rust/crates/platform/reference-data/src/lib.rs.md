# Ownership

This file owns the lib contract for Reference Data `src`. The planned target `src/lib.rs` appears in the [pinned master](../REFERENCE-DATA-DESIGN.md) at source line 389.

Exact owning design pin: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md:389](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L389).

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For lib, link the src record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

**File-specific invariant:** Expose the exact owner-local catalogue, dataset, record, reference, validation, compatibility and other declared descriptor interfaces without performing activation, external acquisition or publication at import. Distinguish stable record/release/snapshot references and separately qualified owner outcomes. Direct owner-local child contracts: `acquisition/mod.rs.md`, `activation/mod.rs.md`, `administration/mod.rs.md`, `catalogue/mod.rs.md`, `compatibility/mod.rs.md`, `concurrency/mod.rs.md`, `datasets/mod.rs.md`, `diagnostics/mod.rs.md`, `distributed/mod.rs.md`, `distribution/mod.rs.md`, `events/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `governance/mod.rs.md`, `history/mod.rs.md`, `identifiers/mod.rs.md`, `indexing/mod.rs.md`, `ingestion/mod.rs.md`, `interoperability/mod.rs.md`, `licensing/mod.rs.md`, `lifecycle/mod.rs.md`, `mappings/mod.rs.md`, `migration/mod.rs.md`, `normalisation/mod.rs.md`, `offline/mod.rs.md`, `overrides/mod.rs.md`, `packages/mod.rs.md`, `performance/mod.rs.md`, `persistence/mod.rs.md`, `privacy/mod.rs.md`, `provenance/mod.rs.md`, `providers/mod.rs.md`, `quality/mod.rs.md`, `query/mod.rs.md`, `records/mod.rs.md`, `recovery/mod.rs.md`, `registry/mod.rs.md`, `relationships/mod.rs.md`, `resilience/mod.rs.md`, `resolution/mod.rs.md`, `retention/mod.rs.md`, `schemas/mod.rs.md`, `scope/mod.rs.md`, `security/mod.rs.md`, `snapshots/mod.rs.md`, `sources/mod.rs.md`, `stewardship/mod.rs.md`, `synchronisation/mod.rs.md`, `temporal/mod.rs.md`, `trust/mod.rs.md`, `updates/mod.rs.md`, `validation/mod.rs.md`, `verification/mod.rs.md`, `versioning/mod.rs.md`.

# Integration

```text
authorized semantic owner and candidate data-package metadata
   ↓
lib
   ↓
typed dataset registry
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R01](../REFERENCE-DATA-ACCEPTANCE-170.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy release B appears in catalogue with schema report Pass but independent compatibility result unresolved. Root exposes descriptive B and unknown compatibility, keeps active release A and its snapshot untouched; no external calls or publication.

Original acceptance trace: `rust/crates/platform/reference-data/REFERENCE-DATA-ACCEPTANCE-170.md#r01`. This is design qualification only; execution and owner acceptance remain NotRun.
