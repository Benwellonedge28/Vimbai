<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `evidence.rs`, `evidence_definition.rs`, `evidence_id.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `evidence_source.rs`, `evidence_status.rs`, `evidence_type.rs`, `evidence_version.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1288.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Identify original evidence and exact revision; custody, origin, accuracy, sufficiency and completeness are independent. Contradictory or partially collected evidence stays visible and cannot silently qualify a conclusion. Expose only the mapped child interfaces from this root: `assessment/`, `classification/`, `collection/`, `evidence.rs`, `evidence_definition.rs`, `evidence_id.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `evidence_source.rs`, `evidence_status.rs`, `evidence_type.rs`, `evidence_version.rs`, `relationships/`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `evidence.rs`, `evidence_definition.rs`, `evidence_id.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `evidence_source.rs`, `evidence_status.rs`, `evidence_type.rs`, `evidence_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized evidence providers and auditors
   ↓
Src Evidence module boundary
   ↓
procedure and review workpapers
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `EvidenceUnavailable`, `CustodyGap`, `SourceUnverified`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EvidenceId`, `IssuerRef`, `SourceRevision`, `ReceiptRef`, `CustodyLink`, `AssertionRef`, `CoverageStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored. In a synthetic composition fixture, import each previously qualified child (`evidence.rs`, `evidence_definition.rs`, `evidence_id.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `evidence_source.rs`, `evidence_status.rs`, `evidence_type.rs`, `evidence_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
