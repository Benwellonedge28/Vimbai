# billing.rs design contract

**Contract:** TRUST6-040 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/billing.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact Money inputs, source document and scope, then stage invoice calculation; no payment or posting implication.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BillingEvidenceUnqualified preserves draft. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-040-A1

Currency changes despite same digits; same-operation replay refuses and posts nothing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep subscription advisory distinct from trade obligation

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e8bc32b7f16aa1af84c22fb8953a6653f4848b50`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Billing and Invoicing own distinct outcomes

**Typed input and preconditions:** Scoped plan, authorized plan revision and typed preview; pinned preview fixed tiers and subscription lookup is Book-scoped..

**Required result:** Label legacy billing calculation advisory; no embedded customer invoice identity or new entitlement implied.

**Failure/no-effect boundary:** No AR, refund, stock, or customer invoice from subscription preview.

**Acceptance cases (NotRun):**

- B113-11-A: Preview returns amount without changing any issued trade document.
- B113-11-B: Equal plan or customer label in another Book does not join boundaries.


## billing plan read ordering and completeness

### Ownership

This file owns the billing plan read ordering and completeness for this scoped source reader. Retain existing compatibility behavior at pinned source line 136.

### Does not own

This file does not own creating business effects, approving accounting treatment, changing owner records or deciding a real customer outcome.

### Invariants

The current scoped reader requests at most 500 plans and orders the returned set by created_at. Preserve compatible shape and ordering; distinguish a bounded result from evidence that no further plans exist.

### Integration

~~~text
Synthetic scoped reader input and existing archive compatibility evidence
   ↓
billing plan read ordering and completeness
   ↓
Qualified read result and local compatibility harness
~~~

### Scalability

Surface incomplete coverage at the configured read budget; do not silently invent unseen rows.

### Determinism

Freeze scope, request and source cutoff; retain independent evidence for each observed result.

### Resource safety

Use safe Rust, read-only fixture stores and bounded work. Trigger no third-party effects.

### Errors

Separate missing owner input, incompatible scope and incomplete coverage from a known empty read.

### Serialization

Preserve the original shape; qualify cut, content and observed coverage separately. No new source mutation.

### Testing

**Proposed; NotRun.** Use 501 synthetic scoped records with distinct creation times. The legacy response has the pinned bounded result; future qualified reader marks cut partial until all slices at that cut are observed.


## Candidate 127: future-split facade boundary (NotRun)

Future billing interface catalogue separates declared plans, term/usage snapshots, candidate rating records and observed business receipts from actual charging or issuing. Existing flat billing.rs remains the sole active implementation root; existing public paths remain unchanged until separately reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L952): aggregation/mod.rs, billing_account.rs, billing_context.rs, billing_contract.rs, billing_cycle.rs, billing_engine.rs, billing_period.rs, billing_policy.rs, calendars/mod.rs, execution/mod.rs, recovery/mod.rs.

**Proposed file-specific acceptance (NotRun).** Plan P1/v1 usage U1 and P1/v2 absent usage. Candidate v2 remains unresolved, no charge or invoice.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the billing module surface contract for Invoicing `billing`. The planned target `src/billing/mod.rs` appears in the [pinned master](../INVOICING-DESIGN.md) at source line 952.

### Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

### Invariants

Schedules and recurring milestones produce candidates, not charges or payment execution. Pin plan and term editions and explicit time/rating basis. Approved usage history cannot be duplicated by retry; unavailable proration inputs are unresolved, not zero. Expose declared child interfaces: `aggregation/`, `billing_account.rs`, `billing_context.rs`, `billing_contract.rs`, `billing_cycle.rs`, `billing_engine.rs`, `billing_period.rs`, `billing_policy.rs`, `calendars/`, `execution/`, `recovery/`. Import is inert and cannot approve or move money. Keep the [existing flat module](billing.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified usage, plan, calendar and latest accepted contract
   ↓
billing module surface
   ↓
billing proposals and reviewed invoice candidate
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible billing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `UsageIncomplete`, `PeriodConflict`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `SubscriptionId`, `PlanEdition`, `OccurrenceId`, `LineageRef`, `UsageWindow`, `Currency`, `ProrationBasis`, `CandidateStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [M](../INVOICING-ACCEPTANCE-159.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
