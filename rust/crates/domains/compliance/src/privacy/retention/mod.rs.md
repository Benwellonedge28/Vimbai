<!-- Src Privacy Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src privacy retention module surface and declared child composition, including `anonymisation_request.rs`, `deletion_eligibility.rs`, `deletion_request.rs`, `disposition_evidence.rs`, `legal_hold_reference.rs`, `retention_exception.rs`, `retention_requirement.rs`, `retention_schedule.rs`. The pinned owner design declares `src/privacy/retention/mod.rs` at line 1468.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate request received, identity/authority verified, approved processing and complete owner execution. Consent withdrawn persists as history; retention hold and audience checks independently gate disposition. Avoid exposing subject existence or data. No external notices or deletion in fixtures. Expose mapped local interfaces: `anonymisation_request.rs`, `deletion_eligibility.rs`, `deletion_request.rs`, `disposition_evidence.rs`, `legal_hold_reference.rs`, `retention_exception.rs`, `retention_requirement.rs`, `retention_schedule.rs`. Importing them does not activate policy or perform an external action. Keep the previously verified interfaces `anonymisation_request.rs`, `deletion_eligibility.rs`, `deletion_request.rs`, `disposition_evidence.rs`, `legal_hold_reference.rs`, `retention_exception.rs`, `retention_requirement.rs`, `retention_schedule.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized privacy case and source-system receipts
   ↓
Src Privacy Retention composition boundary
   ↓
reviewed subject rights and disclosure control
~~~

# Scalability

No semantic limit is imposed on eligible privacy / retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityMissing`, `RetentionHeld`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RequestId`, `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `HoldRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A deletion request is recorded while a hold applies. Keep RequestPending/Held, not deleted; revocation stops further disclosure yet retains qualified original consent history. Exercise the composition with the verified neighboring interfaces `anonymisation_request.rs`, `deletion_eligibility.rs`, `deletion_request.rs`, `disposition_evidence.rs`, `legal_hold_reference.rs`, `retention_exception.rs`, `retention_requirement.rs`, `retention_schedule.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
