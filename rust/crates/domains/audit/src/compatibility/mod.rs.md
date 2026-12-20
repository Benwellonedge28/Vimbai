<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_report.rs`, `deprecation.rs`, `legacy_compliance_response.rs`, `legacy_engagement_request.rs`, `legacy_engagement_response.rs`, `legacy_event_response.rs`, `legacy_sampling_request.rs`, `legacy_sampling_response.rs`, `methodology_compatibility.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3897.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Retain original legacy rows and public behavior until qualified consumers have a versioned migration. Archived display defects remain labelled historic; they cannot be advertised as correct new results. Expose only the mapped child interfaces from this root: `compatibility_adapter.rs`, `compatibility_report.rs`, `deprecation.rs`, `legacy_compliance_response.rs`, `legacy_engagement_request.rs`, `legacy_engagement_response.rs`, `legacy_event_response.rs`, `legacy_sampling_request.rs`, `legacy_sampling_response.rs`, `methodology_compatibility.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `compatibility_report.rs`, `deprecation.rs`, `legacy_compliance_response.rs`, `legacy_engagement_request.rs`, `legacy_engagement_response.rs`, `legacy_event_response.rs`, `legacy_sampling_request.rs`, `legacy_sampling_response.rs`, `methodology_compatibility.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
existing interfaces and preserved snapshots
   ↓
Src Compatibility interface composition
   ↓
compatibility and cutover owners
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `LegacyId`, `Scope`, `AdapterEdition`, `SourceRevision`, `MappingRef`, `Outcome`, `CompatibilityLabel`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A stored historic string says 9500% while the original confidence input was 95%. Demonstrate legacy replay unchanged and separately produce 95% from qualified input in the new route. Unknown inputs never receive guessed confidence. For this module, compare closure over `compatibility_report.rs`, `deprecation.rs`, `legacy_compliance_response.rs`, `legacy_engagement_request.rs`, `legacy_engagement_response.rs`, `legacy_event_response.rs`, `legacy_sampling_request.rs`, `legacy_sampling_response.rs`, `methodology_compatibility.rs`, `schema_compatibility.rs`, `version_negotiation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
