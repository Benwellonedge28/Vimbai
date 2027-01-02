<!-- Accounting registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/chart/templates/registry.rs`, listed in the pinned design. Resolve profile-to-template and revision using configured registry entries; Hustle, Sole Trader and Company need not alias one another. No implementation file exists at the verified revision.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Resolve profile-to-template and revision using configured registry entries; Hustle, Sole Trader and Company need not alias one another. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Authorized Book chart edits and mapped account usage
   ↓
Accounting registry contract
   ↓
Accounting account resolver or chart read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/templates/registry`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Chart / NotRun.** If B is already beneath A, moving A beneath B at the same revision is rejected without modifying either account. Archiving an account with posted history removes it from new selection but preserves its lookup. Separate synthetic fixture: Reuse the display label of registry on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `chart/templates/registry.rs`. Tested by `profiles_resolve_through_configuration`.
