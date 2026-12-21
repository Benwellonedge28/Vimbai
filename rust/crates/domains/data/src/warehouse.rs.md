# warehouse.rs design contract

**Contract:** TRUST9-047 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/warehouse.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Maintain derived versioned analytical projection with provenance and authorized scope; no writer authority over original journals.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WarehouseProjectionIncomplete cannot return certified full dataset. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-047-A1

Missing partition yields explicit coverage gap without rewriting original ledger. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep projection rebuild scoped and qualified

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `999406478b47c0d1d79f98dceaa7fd6086e8b78a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Warehouse projection owner

**Typed input and preconditions:** SourceWatermark, exact identity set, target digest, schema revision and disposition; pinned warehouse describes facts and can log zero-row completion..

**Required result:** Verify independently expected populated or genuinely empty projection at exact cut as a property separate from ledger recovery.

**Failure/no-effect boundary:** Descriptive schema does not certify activation, and simulated zero does not certify emptiness.

**Acceptance cases (NotRun):**

- B110-14-A: Legacy simulated zero remains a compatibility result.
- B110-14-B: Expected 12 stable source identities require exactly 12 mapped target identities, not count-only match.


## Executed-empty versus zero-valued query results

### Ownership

Data owns analytical query execution evidence and coverage of derived projections.

### Does not own

It does not own journal truth, Accounting recognition, or authorization to disclose a report.

### Invariants

The legacy warehouse registers a request with an empty result without aggregating business rows. Preserve the legacy wire response and do not treat it as an executed empty query. A qualified complete grouped query with no matching rows has no groups. A qualified scalar COUNT of the same complete input can be exact zero. An unavailable partition makes either query incomplete, not empty or zero. Rerun on a later source frontier under a new query execution revision; do not rewrite previous report evidence.

### Integration

~~~text
Scoped query plan and verified source frontier
   ↓
Warehouse derived execution and coverage
   ↓
Reporting as-of projection
~~~

### Scalability

Scan bounded pages under one immutable execution revision with partition coverage tokens. At least one missing required partition prevents Complete.

### Determinism

Pin query shape, source cutoff, partition set and effective policy. Treat grouped and scalar result kinds explicitly.

### Resource safety

Use safe Rust, read-only source interfaces, scoped projections and bounded resources. Do not expose denied partition existence via totals.

### Errors

QueryNotExecuted, ProjectionIncomplete and SnapshotMismatch are distinct from ExecutedEmpty and ExactZero.

### Serialization

Carry query/execution ID, result shape, plan edition, exact coverage, source cutoff and explicit status; absence of a result payload is not zero.

### Testing

**Proposed; NotRun.** At one complete cutoff, a grouped query has no groups and scalar COUNT is 0. Inject a missing required partition: neither output qualifies and no posted ledger data changes.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/data/src/warehouse/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `dimensions/mod.rs.md`, `facts/mod.rs.md`, `loading/mod.rs.md`, `model.rs.md`, `namespace.rs.md`, `optimisation/mod.rs.md`, `registry.rs.md`. Expose seven warehouse metadata interfaces retaining grain and qualified publication identity; staged output is not active. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the warehouse module surface contract for Data `warehouse`. The planned target `src/warehouse/mod.rs` appears in the [pinned master](../DATA-DESIGN.md) at source line 385.

### Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

### Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Expose the mapped local interfaces: `dimensions/`, `facts/`, `loading/`, `model.rs`, `namespace.rs`, `optimisation/`, `registry.rs`. Loading a module does not activate permissions or change durable state. Keep the [existing flat module](warehouse.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized source batch and approved transformation edition
   ↓
warehouse module surface
   ↓
qualified warehouse query and reviewed consumers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible warehouse module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [D02](../DATA-ACCEPTANCE-176.md#d02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy warehouse prior edition W1 is published; W2 has equal row count but one absent field. Preserve active W1 and explicit absent field in W2 without release.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d02`.
