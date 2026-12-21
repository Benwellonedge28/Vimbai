<!-- Src Asset Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the Asset Audit composition surface at [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2083): `asset_population.rs`, `asset_existence.rs`, `asset_ownership.rs`, `asset_condition.rs`, `asset_acquisition.rs`, `asset_disposal.rs`, `depreciation_assessment.rs`, `impairment_assessment.rs`, `valuation_evidence.rs`, `asset_conclusion.rs`. It does not re-export Liability Audit child contracts.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose only the declared Asset Audit roles at their original scope and evidence edition. Keep planned and verified interfaces separate. A missing child remains incomplete; it cannot be supplied by a sibling. Import does not create engagements, grant authority, dispatch work or write records.

# Integration

~~~text
qualified business-domain and finance evidence owners
   ↓
Src Asset Audit module boundary
   ↓
sector-specific assertion results
~~~

# Scalability

No semantic limit is imposed on eligible asset audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `OwnerEvidenceMissing`, `LifecycleUnverified`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [A01](../../../assets/ASSETS-ACCEPTANCE-171.md#a01) with isolated synthetic evidence.

Import the ten planned Asset roles with fake owner ports. Distinguish a leased asset from an owned asset with the same display serial. Withhold the impairment child in a second fixture and require incomplete composition without a Liability alias or any source writes.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.
