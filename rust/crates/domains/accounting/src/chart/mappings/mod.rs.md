# Ownership

This file owns the proposed Accounting contract for `src/chart/mappings/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Manage qualified mapping lookup across purpose-scoped namespaces; delegated consumers cannot change chart authority.

No implementation file exists at the verified revision.

Exact planned location: [pinned master](../../../ACCOUNTING-DESIGN.md) line 565; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Manage qualified mapping lookup across purpose-scoped namespaces; delegated consumers cannot change chart authority. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Mapping metadata binds source account identity and exact mapping edition; unqualified mapping must remain distinct from accepted mapping evidence. Exact direct child contracts: `consolidation.rs`, `external_chart.rs`, `financial_statements.rs`, `tax.rs`. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Authorized Book chart edits and mapped account usage
   ↓
Accounting chart/mappings/mod
   ↓
Accounting account resolver or chart read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/mappings/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): A1 mapped under M1, M2 proposed to other category; output M1 evidence and M2 pending separately.

Use the [ACC104-07 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-07) for the end-to-end boundary. Add module-level checks for this specific rule: Manage qualified mapping lookup across purpose-scoped namespaces; delegated consumers cannot change chart authority. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `chart/mappings.rs`. Tested by `a_mapping_is_per_purpose`.
