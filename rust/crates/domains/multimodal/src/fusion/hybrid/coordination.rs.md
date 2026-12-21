# Ownership

This file owns the coordination contract for Multimodal `fusion/hybrid`. The planned target `src/fusion/hybrid/coordination.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1363.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:1363](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L1363).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For coordination, bind the fusion / hybrid record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

**File-specific invariant:** Hybrid-fusion report metadata distinguishes independently supplied candidate references and their source revisions from combined review outcome; conflicting inputs remain unresolved.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
coordination
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible coordination work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two pre-authored invoice candidate summaries conflict and lack agreed result; attach separate provenance references and leave combined qualification unresolved, no media processing.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
