# Ownership

This file owns the requirements contract for Reference Data `datasets`. The planned target `src/datasets/requirements.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 533.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For requirements, link the datasets record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Differentiate mandatory catalog requirements and optional capabilities; missing mandatory versioned metadata prevents qualification rather than creating defaults.

# Integration

```text
authorized semantic owner and candidate data-package metadata
   ↓
requirements
   ↓
typed dataset registry
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Register a synthetic exchange-rate dataset with missing unit basis and show unmet mandatory requirement. Omitting an optional display hint is allowed without inventing the hint.

Original acceptance context: Apply [R01](../../REFERENCE-DATA-ACCEPTANCE-170.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
