# Ownership

This file owns the perception / active module surface contract for Multimodal `perception/active`. The planned target `src/perception/active/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1194.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1194 for `rust/crates/domains/multimodal/src/perception/active/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `clarification.rs`, `evidence_requests.rs`, `feedback.rs`, `information_gaps.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts information_gaps.rs, evidence_requests.rs, clarification.rs, feedback.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `clarification.rs.md`, `evidence_requests.rs.md`, `feedback.rs.md`, `information_gaps.rs.md`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
perception / active module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible perception / active module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for perception/active against its 4 named direct child contracts; omitting feedback.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03).

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
