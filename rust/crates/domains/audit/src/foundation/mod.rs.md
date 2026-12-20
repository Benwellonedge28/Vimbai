<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `assurance_level.rs`, `audit_context.rs`, `audit_status.rs`, `confidence_reference.rs`, `effective_dates.rs`, `evidence_status.rs`, `extensions.rs`, `identifiers.rs`, `invariants.rs`, `references.rs`, `result.rs`, `revision.rs`, `versioning.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 429.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `assurance_level.rs`, `audit_context.rs`, `audit_status.rs`, `confidence_reference.rs`, `effective_dates.rs`, `evidence_status.rs`, `extensions.rs`, `identifiers.rs`, `invariants.rs`, `references.rs`, `result.rs`, `revision.rs`, `versioning.rs`. Importing them does not create an engagement or grant authority. Keep the previously verified interfaces `assurance_level.rs`, `audit_context.rs`, `audit_status.rs`, `confidence_reference.rs`, `effective_dates.rs`, `evidence_status.rs`, `extensions.rs`, `identifiers.rs`, `invariants.rs`, `references.rs`, `result.rs`, `revision.rs`, `versioning.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Src Foundation composition boundary
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. Exercise the composition with the verified neighboring interfaces `assurance_level.rs`, `audit_context.rs`, `audit_status.rs`, `confidence_reference.rs`, `effective_dates.rs`, `evidence_status.rs`, `extensions.rs`, `identifiers.rs`, `invariants.rs`, `references.rs`, `result.rs`, `revision.rs`, `versioning.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
