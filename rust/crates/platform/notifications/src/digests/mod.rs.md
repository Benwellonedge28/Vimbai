# Ownership

This file owns the digests module surface contract for Notifications `digests`. The planned target `src/digests/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1614.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Expose only declared child interfaces: `batch_checkpoint.rs`, `batch_identity.rs`, `batch_partition.rs`, `batch_policy.rs`, `batch_processing.rs`, `batch_progress.rs`, `batch_receipt.rs`, `batch_recovery.rs`, `batch_request.rs`, `digest.rs`, `digest_commitment.rs`, `digest_content.rs`, `digest_delivery.rs`, `digest_grouping.rs`, `digest_identity.rs`, `digest_policy.rs`, `digest_receipt.rs`, `digest_recipient.rs`, `digest_rendering.rs`, `digest_selection.rs`, `digest_window.rs`, `partial_batch_outcome.rs`. Import does not render, publish, transmit or grant access.

A digest records exact included notice identifiers and source window without implying that constituents were delivered.

# Integration

```text
authorized owned notices and pinned schedule intents
   ↓
digests module surface
   ↓
qualified digest or schedule handoff
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible digests module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A two-item digest contains A and B; its aggregate receipt does not change either item's independently observed delivery status.

Apply [P](../../NOTIFICATIONS-ACCEPTANCE-156.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
