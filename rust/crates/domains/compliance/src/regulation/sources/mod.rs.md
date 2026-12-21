<!-- Src Regulation Sources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `judicial_decision_reference.rs`, `legislation_reference.rs`, `official_publication_reference.rs`, `regulatory_notice_reference.rs`, `statutory_instrument_reference.rs`, `treaty_reference.rs`. The pinned owner design declares `src/regulation/sources/mod.rs` at line 450.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `judicial_decision_reference.rs`, `legislation_reference.rs`, `official_publication_reference.rs`, `regulatory_notice_reference.rs`, `statutory_instrument_reference.rs`, `treaty_reference.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `judicial_decision_reference.rs`, `legislation_reference.rs`, `official_publication_reference.rs`, `regulatory_notice_reference.rs`, `statutory_instrument_reference.rs`, `treaty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved policy records and qualified institutional scope
   ↓
Src Regulation Sources interface composition
   ↓
scoped obligation review
~~~

# Scalability

No semantic limit is imposed on eligible regulation / sources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. The same control text appears in two framework editions needing different scopes. Without approved applicability and effective date neither qualifies a finding or grant. For this module, compare closure over `judicial_decision_reference.rs`, `legislation_reference.rs`, `official_publication_reference.rs`, `regulatory_notice_reference.rs`, `statutory_instrument_reference.rs`, `treaty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
