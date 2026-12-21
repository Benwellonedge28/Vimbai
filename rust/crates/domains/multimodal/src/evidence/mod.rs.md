# Ownership

This file owns the evidence module surface contract for Multimodal `evidence`. The planned target `src/evidence/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1535.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. Expose only the mapped direct local interfaces: `references.rs`, `original.rs`, `derived.rs`, `regions.rs`, `integrity.rs`, `manifests.rs`, `retention.rs`, `redaction.rs`, `chain_of_custody.rs`, `replay/`. The separately owned [provenance sibling](../provenance/mod.rs.md) retains the original provenance references: `source.rs`, `device.rs`, `provider.rs`, `model.rs`, `configuration.rs`, `transformations.rs`, `timestamps.rs`, `signatures.rs`, `verification.rs`. These nine contracts are independent sibling interfaces, not direct evidence children; no ownership or external authority transfers across that boundary. Importing starts neither processing nor financial effects.

# Integration

```text
authorized revision edit or read acceptance
   ↓
evidence module surface
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify nine evidence leaves and one replay child surface, with its three exact direct replay leaves; preserve all nine separately owned provenance descriptors. Missing original evidence, an incorrect replay revision or wrong-owner child must keep the observation incomplete without changing its prior reviewed record. Neither a provenance reference nor the import of any facade constitutes review, posting, disclosure or cryptographic verification.

Apply [M04](../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
