<!-- Physical Observation; planned design only, no implementation claimed. -->

# Ownership

This file owns the physical observation contract within Audit `evidence/classification`. Planned target `src/evidence/classification/physical_observation.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1312. The planned target `src/evidence/classification/physical_observation.rs` is declared in its pinned owner design, line 1312.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Identify original evidence and exact revision; custody, origin, accuracy, sufficiency and completeness are independent. Contradictory or partially collected evidence stays visible and cannot silently qualify a conclusion. Keep the physical observation value attached to the qualified evidence / classification work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
authorized evidence providers and auditors
   ↓
Physical Observation
   ↓
procedure and review workpapers
~~~

# Scalability

No semantic limit is imposed on eligible physical observation inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `EvidenceUnavailable`, `CustodyGap`, `SourceUnverified`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EvidenceId`, `IssuerRef`, `SourceRevision`, `ReceiptRef`, `CustodyLink`, `AssertionRef`, `CoverageStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored. In the physical observation projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
