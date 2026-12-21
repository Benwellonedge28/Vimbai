<!-- Src Reinsurance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumed_exposure.rs`, `automatic_cession.rs`, `ceded_exposure.rs`, `facultative_placement.rs`, `reinsurance_register.rs`, `reinsurer_reference.rs`, `retention.rs`, `treaty_period.rs`, `treaty_reference.rs`. The pinned owner design declares `src/reinsurance/mod.rs` at line 774.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. Expose only mapped local interfaces: `administration/`, `assumed_exposure.rs`, `automatic_cession.rs`, `ceded_exposure.rs`, `facultative_placement.rs`, `nonproportional/`, `proportional/`, `recoverables/`, `reinsurance_register.rs`, `reinsurer_reference.rs`, `retention.rs`, `retrocession/`, `treaty_period.rs`, `treaty_reference.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `assumed_exposure.rs`, `automatic_cession.rs`, `ceded_exposure.rs`, `facultative_placement.rs`, `reinsurance_register.rs`, `reinsurer_reference.rs`, `retention.rs`, `treaty_period.rs`, `treaty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
participant scope and signed allocation terms
   ↓
Src Reinsurance interface composition
   ↓
coverage and recoverables views
~~~

# Scalability

No semantic limit is imposed on eligible reinsurance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ParticipationUnproven`, `TreatyNotEffective`, `AllocationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt. For this module, compare closure over `assumed_exposure.rs`, `automatic_cession.rs`, `ceded_exposure.rs`, `facultative_placement.rs`, `reinsurance_register.rs`, `reinsurer_reference.rs`, `retention.rs`, `treaty_period.rs`, `treaty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
