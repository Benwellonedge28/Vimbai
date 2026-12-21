# Ownership

This file owns the movement contract for Multimodal `perception/objects`. The planned target `src/perception/objects/movement.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1186.

Exact owning design pin: [rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md:1186](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md#L1186).

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For movement, bind the perception / objects record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

**File-specific invariant:** Movement observation catalogue stores an externally supplied inventory-document status label and source revision separately from qualified object identity or physical event evidence.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
movement
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible movement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two fictional merchandise-document observations list “relocation reported” with different evidence references, neither owner-confirmed. Retain both candidate references and no measured movement or stock effect.

Original acceptance trace: `rust/crates/domains/multimodal/MULTIMODAL-ACCEPTANCE-173.md#m03`. This is design qualification only; execution and owner acceptance remain NotRun.
