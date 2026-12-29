## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

# Ownership

This file owns the signature envelope contract for Standards `integrity`. The planned target `src/integrity/signature_envelope.rs` appears in the [pinned master](../../STANDARDS-DESIGN.md) at source line 915.

Exact planned placement: [pinned master](../../STANDARDS-DESIGN.md) at source line 915; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

Keep catalogue visibility distinct from reproduction rights and actual package verification. Diagnostics use redacted fixture references; no reproduction of restricted standards content. For signature envelope, bound the integrity record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Standards evidence-envelope metadata retains opaque owner result ID and catalogue edition independently of content access or reproduction rights.

# Integration

```text
source provenance and permitted publication metadata
   ↓
signature envelope
   ↓
authorized readers and verification
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible signature envelope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RightsDenied`, `ContentUnverified`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `licence_scope`, `evidence_revision`, `verification_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture standard ref S version 2 points to evidence for V1; display old reference and unknown current grade without rights inference.

Apply [S04](../../STANDARDS-ACCEPTANCE-172.md#s04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
