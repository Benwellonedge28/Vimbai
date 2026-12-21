# chart.rs design contract

**Contract:** TRUST7-038 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/chart.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve stable chart/account identity and exact revision at stated effective date, preserving historical alias meaning.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ChartAccountRevisionUnavailable prevents latest fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-038-A1

Account display code reused: old report resolves former stable ID or explicitly refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified opening chart receipt

### Ownership

This file owns Versioned standard seeds.

### Does not own

This file does not own Posting balances.

### Invariants

Preserve pre-existing customized account identities; equal account labels do not prove intended seed identity.

### Integration

~~~text
Book kind and exact catalogue revision
   ↓
Qualified opening chart receipt
   ↓
Ledger accounts and UI
~~~

### Scalability

Page qualified account set.

### Determinism

Pin stable chart identities.

### Resource safety

No overwrite of customized accounts.

### Errors

ChartConflict, CoverageIncomplete.

### Serialization

Account IDs and template revision.

### Testing

**Proposed; NotRun.** Same count with mismatched account IDs fails on configured backend.


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the proposed Accounting contract for `src/chart/mod.rs`, listed in the [pinned design](../ACCOUNTING-DESIGN.md). Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope.

No implementation file exists at the verified revision.

Future planned module rust/crates/domains/accounting/src/chart/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 547.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: The chart composition facade preserves exact account links, template and mapping revisions while historical and proposed versions remain distinct. Exact direct child designs: `account.rs.md`, `classification.rs.md`, `hierarchy/mod.rs.md`, `lifecycle/mod.rs.md`, `mappings/mod.rs.md`, `normal_balance.rs.md`, `templates/mod.rs.md`, `validation/mod.rs.md`.

# Integration

```text
Authorized Book chart edits and mapped account usage
   ↓
Accounting chart/mod
   ↓
Accounting account resolver or chart read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Two charts share labels but distinct IDs and mapping editions; direct child list contains each exact local namespace once, preserve prior import names and no account mutation.

Use the [ACC104-07 acceptance case](../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-07) for the end-to-end boundary. Add module-level checks for this specific rule: Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.
