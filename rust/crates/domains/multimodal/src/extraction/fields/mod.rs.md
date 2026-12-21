# Ownership

This file owns the extraction / fields module surface contract for Multimodal `extraction/fields`. The planned target `src/extraction/fields/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1210.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:1210](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L1210).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `addresses.rs`, `amounts.rs`, `currencies.rs`, `dates.rs`, `identifiers.rs`, `names.rs`, `quantities.rs`, `references.rs`. Importing starts neither processing nor financial effects.

**File-specific invariant:** Expose exactly these owner-local direct contracts: dates.rs, currencies.rs, amounts.rs, quantities.rs, references.rs, names.rs, addresses.rs, identifiers.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `addresses.rs.md`, `amounts.rs.md`, `currencies.rs.md`, `dates.rs.md`, `identifiers.rs.md`, `names.rs.md`, `quantities.rs.md`, `references.rs.md`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
extraction / fields module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible extraction / fields module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/extraction/fields declares all 8 direct contracts except identifiers.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
