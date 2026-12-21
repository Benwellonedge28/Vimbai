<!-- Reporting publication verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the publication verification contract for Reporting `verification`. The planned target `src/verification/publication_verification.rs` appears in the pinned master at source line 2886.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external dispatch, physical control, or financial effect.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Qualify publication verification against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

# Integration

~~~text
qualified source-owner decisions and protected evidence
   ↓
Reporting publication verification contract
   ↓
independent verifier and authorized output readers
~~~

# Scalability

No semantic limit is imposed on eligible publication verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageMissing`, `VerifiedOwnerMissing`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Revision`, `Scope`, `PolicyEdition`, `GrantedPurpose`, `EvidenceCoverage`, `VerificationOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A revoked user cannot obtain title/row count/body after caching. A verified digest on incomplete inputs still yields incomplete verification. Verify the publication verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
