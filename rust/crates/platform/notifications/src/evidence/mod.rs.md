<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `authorisation_evidence.rs`, `cancellation_evidence.rs`, `content_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `dispatch_evidence.rs`, `evidence_manifest.rs`, `expiration_evidence.rs`, `generation_evidence.rs`, `generation_verification.rs`, `lifecycle_verification.rs`, `notification_evidence.rs`, `preference_evidence.rs`, `producer_evidence.rs`, `producer_verification.rs`, `provenance_verification.rs`, `provider_receipt_verification.rs`, `read_evidence.rs`, `recipient_evidence.rs`, `recipient_verification.rs`, `template_revision_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2670.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `authorisation_evidence.rs`, `cancellation_evidence.rs`, `content_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `dispatch_evidence.rs`, `evidence_manifest.rs`, `expiration_evidence.rs`, `generation_evidence.rs`, `generation_verification.rs`, `lifecycle_verification.rs`, `notification_evidence.rs`, `preference_evidence.rs`, `producer_evidence.rs`, `producer_verification.rs`, `provenance_verification.rs`, `provider_receipt_verification.rs`, `read_evidence.rs`, `recipient_evidence.rs`, `recipient_verification.rs`, `template_revision_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `authorisation_evidence.rs`, `cancellation_evidence.rs`, `content_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `dispatch_evidence.rs`, `evidence_manifest.rs`, `expiration_evidence.rs`, `generation_evidence.rs`, `generation_verification.rs`, `lifecycle_verification.rs`, `notification_evidence.rs`, `preference_evidence.rs`, `producer_evidence.rs`, `producer_verification.rs`, `provenance_verification.rs`, `provider_receipt_verification.rs`, `read_evidence.rs`, `recipient_evidence.rs`, `recipient_verification.rs`, `template_revision_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified notification intent and owner responses
   ↓
Src Evidence module boundary
   ↓
durable delivery state and verified recipient review
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit a synthetic delivery attempt then lose reply. Resolve by original operation; report the exact provider state once without duplicate send. An expired intent remains expired rather than switching channel. In a synthetic composition fixture, import each previously qualified child (`authorisation_evidence.rs`, `cancellation_evidence.rs`, `content_verification.rs`, `delivery_evidence.rs`, `delivery_verification.rs`, `dispatch_evidence.rs`, `evidence_manifest.rs`, `expiration_evidence.rs`, `generation_evidence.rs`, `generation_verification.rs`, `lifecycle_verification.rs`, `notification_evidence.rs`, `preference_evidence.rs`, `producer_evidence.rs`, `producer_verification.rs`, `provenance_verification.rs`, `provider_receipt_verification.rs`, `read_evidence.rs`, `recipient_evidence.rs`, `recipient_verification.rs`, `template_revision_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
