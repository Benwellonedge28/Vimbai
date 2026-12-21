<!-- Src Documentation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assembly_deadline.rs`, `audit_file.rs`, `current_file.rs`, `document_reference.rs`, `documentation_completeness.rs`, `documentation_evidence.rs`, `documentation_requirement.rs`, `file_index.rs`, `final_file_assembly.rs`, `permanent_file.rs`, `post_assembly_amendment.rs`. The pinned owner design declares `src/documentation/mod.rs` at line 1405.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Identify original evidence and exact revision; custody, origin, accuracy, sufficiency and completeness are independent. Contradictory or partially collected evidence stays visible and cannot silently qualify a conclusion. Expose only the mapped child interfaces from this root: `assembly_deadline.rs`, `audit_file.rs`, `current_file.rs`, `document_reference.rs`, `documentation_completeness.rs`, `documentation_evidence.rs`, `documentation_requirement.rs`, `file_index.rs`, `final_file_assembly.rs`, `permanent_file.rs`, `post_assembly_amendment.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `assembly_deadline.rs`, `audit_file.rs`, `current_file.rs`, `document_reference.rs`, `documentation_completeness.rs`, `documentation_evidence.rs`, `documentation_requirement.rs`, `file_index.rs`, `final_file_assembly.rs`, `permanent_file.rs`, `post_assembly_amendment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized evidence providers and auditors
   ↓
Src Documentation interface composition
   ↓
procedure and review workpapers
~~~

# Scalability

No semantic limit is imposed on eligible documentation module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `EvidenceUnavailable`, `CustodyGap`, `SourceUnverified`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EvidenceId`, `IssuerRef`, `SourceRevision`, `ReceiptRef`, `CustodyLink`, `AssertionRef`, `CoverageStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored. For this module, compare closure over `assembly_deadline.rs`, `audit_file.rs`, `current_file.rs`, `document_reference.rs`, `documentation_completeness.rs`, `documentation_evidence.rs`, `documentation_requirement.rs`, `file_index.rs`, `final_file_assembly.rs`, `permanent_file.rs`, `post_assembly_amendment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
