# integrity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The identity of a register is a SHA-256 digest of everything in it, in `registry/snapshots/snapshot_id.rs`. A file is checked against it in `updates/verification.rs`.

# Ownership

This file owns the integrity module surface contract for Currency `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at source line 540.

Exact planned placement: [pinned master](../../CURRENCY-DESIGN.md) at source line 540; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. Expose only the applicable mapped interfaces: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `trust_reference.rs`, `verifier.rs`. Importing a module does not adopt a rule or change canonical records.

Reconciliation rule: Currency integrity read facade keeps source metadata and separately observed evidence coverage independent from displayed exchange or currency values. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `integrity_report.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `trust_reference.rs`, `verifier.rs`.

# Integration

```text
direct source observations and isolated fixtures
   ↓
integrity module surface
   ↓
scoped verification and reconciliation
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional currency descriptor has a well-formed ID but external evidence grade absent; display ID and unknown evidence result, no qualified-source claim.

Apply [C04](../../CURRENCY-ACCEPTANCE-172.md#c04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
