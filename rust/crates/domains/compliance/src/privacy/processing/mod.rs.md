<!-- Src Privacy Processing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `controller_reference.rs`, `data_category_reference.rs`, `lawful_basis.rs`, `processing_activity.rs`, `processing_activity_review.rs`, `processing_purpose.rs`, `processing_register.rs`, `processor_reference.rs`. The pinned owner design declares `src/privacy/processing/mod.rs` at line 1424.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate request received, identity/authority verified, approved processing and complete owner execution. Consent withdrawn persists as history; retention hold and audience checks independently gate disposition. Avoid exposing subject existence or data. No external notices or deletion in fixtures. Expose mapped local interfaces: `controller_reference.rs`, `data_category_reference.rs`, `lawful_basis.rs`, `processing_activity.rs`, `processing_activity_review.rs`, `processing_purpose.rs`, `processing_register.rs`, `processor_reference.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `controller_reference.rs`, `data_category_reference.rs`, `lawful_basis.rs`, `processing_activity.rs`, `processing_activity_review.rs`, `processing_purpose.rs`, `processing_register.rs`, `processor_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized privacy case and source-system receipts
   ↓
Src Privacy Processing interface composition
   ↓
reviewed subject rights and disclosure control
~~~

# Scalability

No semantic limit is imposed on eligible privacy / processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityMissing`, `RetentionHeld`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RequestId`, `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `HoldRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A deletion request is recorded while a hold applies. Keep RequestPending/Held, not deleted; revocation stops further disclosure yet retains qualified original consent history. For this module, compare closure over `controller_reference.rs`, `data_category_reference.rs`, `lawful_basis.rs`, `processing_activity.rs`, `processing_activity_review.rs`, `processing_purpose.rs`, `processing_register.rs`, `processor_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
