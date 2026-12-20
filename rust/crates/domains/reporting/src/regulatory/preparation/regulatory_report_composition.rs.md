<!-- Reporting regulatory report composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the regulatory report composition contract for Reporting `regulatory/preparation`. The planned target `src/regulatory/preparation/regulatory_report_composition.rs` appears in the pinned master at source line 1449.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Preserve legacy record semantics and lineage. Prepared, locally validated, submitted, accepted and externally acknowledged are distinct. No legal filing decision or external submission by this design. Carry regulatory report composition with the exact qualified regulatory / preparation record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified filing definitions, recommendations and legacy evidence
   ↓
Reporting regulatory report composition contract
   ↓
reviewed report compatibility and submission evidence
~~~

# Scalability

No semantic limit is imposed on eligible regulatory report composition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `AuthorityMissing`, `SubmissionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `LegacyId`, `ProtocolEdition`, `RequirementRef`, `Scope`, `VerificationStatus`, `ExternalReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A prepared filing with successful schema validation remains Prepared; prior records last labelled Delivered by address alone remain historical unverified dispositions. Verify the regulatory report composition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
