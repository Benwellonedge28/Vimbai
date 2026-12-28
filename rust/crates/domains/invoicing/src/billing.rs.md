# billing.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A subscription runs a month, three months or a year, and any other cycle is refused | `a_subscription_takes_the_plans_tier_and_runs_its_cycle` |
| An upgrade costs the part of the month that is left, by the days that month has | `an_upgrade_is_quoted_from_the_fixed_table_and_the_days_left` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/invoicing/src/billing.rs` to the master-planned future façade `rust/crates/domains/invoicing/src/billing/mod.rs` (master `rust/crates/domains/invoicing/INVOICING-DESIGN.md:952`). The current flat module remains the single active implementation. Current source SHA-256: `f90ef6b2606fd978d2347db7d45ff196d4237c41838cfd07512d8662824952cd`, predecessor design SHA-256: `46093fce473c167b1c257a556b01c5c45caf2204723688cec203282242665e24`. The current owner contract describes: Bind exact Money inputs, source document and scope, then stage invoice calculation; no payment or posting implication.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `billing.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `PLAN` (L23), `SUBSCRIPTION` (L26), `TIER_PRICES` (L30), `create_plan` (L100), `list_plans` (L136), `subscribe` (L143), `subscriptions_for_company` (L190), `preview_upgrade` (L205).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
billing flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`billing_engine.rs.md`](billing/billing_engine.rs.md) (SHA-256 `a9b83870f8a7ec76597131a71261f4b018503ecdb3eb71cd91cd01b6093c0a73`).
- [`billing_context.rs.md`](billing/billing_context.rs.md) (SHA-256 `102404cba2382956e17830d2d2e8eda283a730569e0ed355024c191272dd5036`).
- [`billing_contract.rs.md`](billing/billing_contract.rs.md) (SHA-256 `715bfa63b64b669a6ca37c4a1607c465d201a4cda8d391239eb6472fb24744ee`).
- [`billing_policy.rs.md`](billing/billing_policy.rs.md) (SHA-256 `fc6f55c6f9c3e49980721c5840d44998613874a50f7a38285d5ab45df4a39c5a`).
- [`billing_account.rs.md`](billing/billing_account.rs.md) (SHA-256 `ca5ca2498b70dd0c3af04eeeb5a74ed7480968133cd6fd15d6e141d2a81190b0`).
- [`billing_period.rs.md`](billing/billing_period.rs.md) (SHA-256 `7e831bedba2bfc50f0b2ac2d50986116cd8325a5146702ec2a8002b6fc6e027b`).
- [`billing_cycle.rs.md`](billing/billing_cycle.rs.md) (SHA-256 `7f0bf55cb084f6c2506a457a702598b4a954956cb6e981c3d8f2c451e6abce37`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-8386 (NotRun).** Compare the pinned `PLAN` declaration at source line 23 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_plan_keeps_what_it_is_given_and_defaults_its_limits`, `a_subscription_takes_the_plans_tier_and_runs_its_cycle`, `another_books_plan_cannot_be_subscribed_to`, `an_upgrade_is_quoted_from_the_fixed_table_and_the_days_left`, `an_upgrade_can_decline_to_prorate` No source migration, build, or runtime acceptance was performed.
