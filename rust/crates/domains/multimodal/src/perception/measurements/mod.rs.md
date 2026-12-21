# Ownership

This file owns the perception / measurements module surface contract for Multimodal `perception/measurements`. The planned target `src/perception/measurements/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1188.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1188 for `rust/crates/domains/multimodal/src/perception/measurements/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `calibration.rs`, `dimensions.rs`, `quantities.rs`, `units.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts quantities.rs, units.rs, dimensions.rs, calibration.rs; façade registration is not evidence of recognition, completion, disclosure, authority or provider execution.

Exact direct planned child contracts: `calibration.rs.md`, `dimensions.rs.md`, `quantities.rs.md`, `units.rs.md`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
perception / measurements module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible perception / measurements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for perception/measurements against its 4 named direct child contracts; omitting calibration.rs is incomplete. Restoring that descriptor gives metadata closure only and no runtime effect.

Case trace: [m03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03).

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
