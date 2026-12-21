<!-- Src Payment Terms interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `terms_definition.rs`, `terms_registry.rs`, `terms_resolution.rs`, `terms_version.rs`. The pinned owner design declares `src/payment_terms/mod.rs` at line 982.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Expose declared child interfaces: `amendments/`, `calendars/`, `discounts/`, `methods/`, `terms_definition.rs`, `terms_registry.rs`, `terms_resolution.rs`, `terms_version.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `terms_definition.rs`, `terms_registry.rs`, `terms_resolution.rs`, `terms_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original issued document and independently approved changes
   ↓
Src Payment Terms interface composition
   ↓
reviewed corrections and contractual timing
~~~

# Scalability

No semantic limit is imposed on eligible payment terms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence. For this module, compare closure over `terms_definition.rs`, `terms_registry.rs`, `terms_resolution.rs`, `terms_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
