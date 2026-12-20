<!-- Src Verification Independent interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `verification_input.rs`, `verification_limitation.rs`, `verification_manifest.rs`, `verification_package.rs`, `verification_procedure.rs`, `verification_report.rs`. The pinned owner design declares `src/verification/independent/mod.rs` at line 1662.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Expose only the mapped child interfaces from this root: `verification_input.rs`, `verification_limitation.rs`, `verification_manifest.rs`, `verification_package.rs`, `verification_procedure.rs`, `verification_report.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `verification_input.rs`, `verification_limitation.rs`, `verification_manifest.rs`, `verification_package.rs`, `verification_procedure.rs`, `verification_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
canonical audited evidence and approved verification providers
   ↓
Src Verification Independent interface composition
   ↓
independent verification report
~~~

# Scalability

No semantic limit is imposed on eligible verification / independent module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ProviderUnavailable`, `MissingCheckpoint`, `CoverageGap`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Use a synthetic timeline of 12 required entries with only 11 present. Eleven valid integrity results still produce incomplete verification. A complete snapshot from a different scope never satisfies the original request. For this module, compare closure over `verification_input.rs`, `verification_limitation.rs`, `verification_manifest.rs`, `verification_package.rs`, `verification_procedure.rs`, `verification_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
