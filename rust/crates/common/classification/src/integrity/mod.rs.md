## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: no published scheme is bundled, so nothing is signed or checked against a digest.

# Ownership

This file owns the integrity module surface contract for Classification `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 825.

Exact planned placement: [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 825; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Schema validity and genuine owner evidence are distinct; retain unresolved inputs and refuse false zero or pass. Expose only the applicable mapped interfaces: `canonical_representation.rs`, `digest_reference.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`. Importing a module does not adopt a rule or change canonical records.

Reconciliation rule: Classification integrity view retains source edition and distinct observed evidence grades rather than inferring authority from metadata shape. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`.

# Integration

```text
reviewed code source evidence and isolated fixtures
   ↓
integrity module surface
   ↓
verification and authorized diagnostics
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnverified`, `NotRun`, `InputMalformed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `scope_ref`, `input_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A catalogue metadata record parses but required external result grade unavailable; preserve parse status and unknown evidence grade separately.

Apply [L04](../../CLASSIFICATION-ACCEPTANCE-172.md#l04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
