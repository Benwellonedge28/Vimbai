# Ownership

This file owns the proposed Accounting contract for `src/cost_accounting/mod.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Compose accounting interpretation of cost inputs without usurping Costing source records or Calculations arithmetic.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1158; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Compose accounting interpretation of cost inputs without usurping Costing source records or Calculations arithmetic. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Cost view retains source cost records, observed allocation and separately recorded financial effect references independently. Direct child contracts: `cost_centres.rs`, `cost_objects.rs`, `direct_costs.rs`, `indirect_costs.rs`, `profit_centres.rs`.

# Integration

```text
Qualified Costing facts and accepted ledger postings
   ↓
Accounting cost_accounting/mod
   ↓
Accounting cost allocation or variance view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `cost_accounting/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Incomparable driver units; zero divisor; mixed currency or cutoff. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): A synthetic cost observation 20 has no allocation or journal evidence; output only source 20 and unknown downstream outcomes.

Use the [ACC104-04 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-04) for the end-to-end boundary. Add module-level checks for this specific rule: Compose accounting interpretation of cost inputs without usurping Costing source records or Calculations arithmetic. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `cost_accounting.rs`. Tested by `missing_downstream_evidence_stays_unknown`.
