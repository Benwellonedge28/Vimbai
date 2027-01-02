# Ownership

This file owns the proposed Accounting contract for `src/reliability/mod.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Coordinate evidence-based retries and recovery without becoming a second authoritative journal or runtime.

No implementation file exists at the verified revision.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1604; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `OperationId, EffectKind, InputRevision, Outcome, RetryClass`. Coordinate evidence-based retries and recovery without becoming a second authoritative journal or runtime. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Recovery qualification compares original operation links and source IDs before exposing a recovered projection as complete; matching monetary control totals alone is insufficient. Explicit child contracts: `consistency_checks.rs`, `diagnostics.rs`, `incomplete_work.rs`, `operation_identity.rs`, `projection_rebuild.rs`, `reconciliation_after_recovery.rs`, `recovery_coordinator.rs`, `retry_classification.rs`.

# Integration

```text
Durable receipts, policy decisions and source evidence
   ↓
Accounting reliability/mod
   ↓
Accounting workflow recovery or permitted manual review
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `reliability/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Unknown receipt; incompatible request; mismatched restored source link. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `OperationId, EffectKind, InputRevision, Outcome, RetryClass`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): Restored archive A reports USD20 with original link O2 while manifest expects O1 USD20. Recovery report remains blocked with explicit link mismatch; no new accounting record.

Use the [ACC104-10 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-10) for the end-to-end boundary. Add module-level checks for this specific rule: Coordinate evidence-based retries and recovery without becoming a second authoritative journal or runtime. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `reliability.rs`.
