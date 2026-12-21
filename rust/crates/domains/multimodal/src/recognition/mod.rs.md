# Ownership

This file owns the recognition module surface contract for Multimodal `recognition`. The planned target `src/recognition/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 836.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:836](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L836).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `barcode/`, `contracts.rs`, `dispatcher.rs`, `engine.rs`, `handwriting/`, `mathematical/`, `micr/`, `objects/`, `ocr/`, `omr/`, `qr/`, `registry.rs`, `results.rs`, `signals/`, `signatures/`, `speech/`. Importing starts neither processing nor financial effects.

**File-specific invariant:** The archived mapped-interface list records the prior qualified subset only; now include newly reconciled declaration-only module-entry contracts by exact master path, without activating or implementing any capability. The recognition facade exposes the exact declared child contracts as an evidence catalogue only; externally supplied observations, provider declarations, review and authoritative outcome stay distinct. No live recognition or inference is performed. Direct owner-local child contracts: `barcode/mod.rs.md`, `contracts.rs.md`, `custom/mod.rs.md`, `dispatcher.rs.md`, `engine.rs.md`, `handwriting/mod.rs.md`, `mathematical/mod.rs.md`, `micr/mod.rs.md`, `objects/mod.rs.md`, `ocr/mod.rs.md`, `omr/mod.rs.md`, `qr/mod.rs.md`, `registry.rs.md`, `results.rs.md`, `signals/mod.rs.md`, `signatures/mod.rs.md`, `speech/mod.rs.md`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
recognition module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recognition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M03](../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy receipt evidence refs R1 and R2 have inconsistent totals and are marked unresolved; catalogue preserves both, no financial handoff, no processing or inferred identity.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
