<!-- Src Engagement Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance.rs`, `archiving.rs`, `authorisation.rs`, `cancellation.rs`, `completion.rs`, `execution.rs`, `issuance.rs`, `planning.rs`, `proposed.rs`, `reopening.rs`, `review.rs`, `suspension.rs`. The pinned owner design declares `src/engagement/lifecycle/mod.rs` at line 628.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `acceptance.rs`, `archiving.rs`, `authorisation.rs`, `cancellation.rs`, `completion.rs`, `execution.rs`, `issuance.rs`, `planning.rs`, `proposed.rs`, `reopening.rs`, `review.rs`, `suspension.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `acceptance.rs`, `archiving.rs`, `authorisation.rs`, `cancellation.rs`, `completion.rs`, `execution.rs`, `issuance.rs`, `planning.rs`, `proposed.rs`, `reopening.rs`, `review.rs`, `suspension.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Src Engagement Lifecycle interface composition
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible engagement / lifecycle module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. For this module, compare closure over `acceptance.rs`, `archiving.rs`, `authorisation.rs`, `cancellation.rs`, `completion.rs`, `execution.rs`, `issuance.rs`, `planning.rs`, `proposed.rs`, `reopening.rs`, `review.rs`, `suspension.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
