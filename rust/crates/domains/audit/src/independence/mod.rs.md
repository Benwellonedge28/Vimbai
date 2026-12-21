<!-- Src Independence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `auditor_rotation.rs`, `conflict_of_interest.rs`, `engagement_eligibility.rs`, `financial_interest_reference.rs`, `independence_assessment.rs`, `independence_declaration.rs`, `previous_service_reference.rs`, `related_party_reference.rs`. The pinned owner design declares `src/independence/mod.rs` at line 552.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Declare verified role, open threats and any approved safeguard separately. Someone who performed the work cannot satisfy independent review; incomplete conflict evidence blocks qualification. Expose only the mapped child interfaces from this root: `auditor_rotation.rs`, `conflict_of_interest.rs`, `engagement_eligibility.rs`, `financial_interest_reference.rs`, `independence_assessment.rs`, `independence_declaration.rs`, `previous_service_reference.rs`, `related_party_reference.rs`, `safeguards/`, `threats/`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `auditor_rotation.rs`, `conflict_of_interest.rs`, `engagement_eligibility.rs`, `financial_interest_reference.rs`, `independence_assessment.rs`, `independence_declaration.rs`, `previous_service_reference.rs`, `related_party_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified assignment and independence declarations
   ↓
Src Independence interface composition
   ↓
engagement eligibility and quality review
~~~

# Scalability

No semantic limit is imposed on eligible independence module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ConflictUnresolved`, `IndependenceViolation`, `AuthorityMissing`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `ActorRef`, `RoleRef`, `ConflictRef`, `SafeguardRef`, `ReviewRef`, `EffectiveAt`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. One actor performs the test and requests independent sign-off. Refuse the sign-off; only a separately eligible reviewer can approve the same revision with current authority. For this module, compare closure over `auditor_rotation.rs`, `conflict_of_interest.rs`, `engagement_eligibility.rs`, `financial_interest_reference.rs`, `independence_assessment.rs`, `independence_declaration.rs`, `previous_service_reference.rs`, `related_party_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
