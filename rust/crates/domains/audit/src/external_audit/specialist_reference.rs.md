<!-- Specialist Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the specialist reference contract within Audit `external_audit`. Planned target `src/external_audit/specialist_reference.rs` appears in the [pinned master](../../AUDIT-DESIGN.md) at source line 1826. The pinned owner design declares `src/external_audit/specialist_reference.rs` at line 1826.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Specialist reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Specialist Reference
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible specialist reference inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. In the specialist reference projection verify: Pin engagement scope, objective, methods and authority before work starts. No owner state changes when inspecting the result.
