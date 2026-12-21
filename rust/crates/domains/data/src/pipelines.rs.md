# pipelines.rs design contract

**Contract:** TRUST9-046 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/pipelines.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin source revisions, transform edition and destination scope; stage immutable derived artifacts before verified owner activation.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PipelineSourceCutChanged refuses mixed-cut result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-046-A1

Replace one source after pin and prove output uses original cut or explicit restart, never mixture. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Bind replay to owner-confirmed ordered stages

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f6e30a418ca6755cb96bb89fdd28c62928c204d3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Data pipeline and sink owner

**Typed input and preconditions:** OriginalRunId, ordered stage receipts, input digest, candidate pin and target checkpoint; pinned pipeline stamps completion for an empty run..

**Required result:** Return replay witness only when actual stages and sink effects independently verified; empty expected coverage explicitly distinguishable.

**Failure/no-effect boundary:** Completed status does not establish recovery, and unknown sink effect never permits new run identity.

**Acceptance cases (NotRun):**

- B110-13-A: Empty completed run does not demonstrate recovered dataset.
- B110-13-B: Lost ACK after owner's sink commit resolves original operation without duplicate rows.


## Qualified pipeline binds stable dataset identities

### Ownership

This file owns staged transform binding to exact source and target IDs.

### Does not own

This file does not own activating external domains or interpreting a display label as scope.

### Invariants

Legacy run walks stored step descriptions and reports completed with rows_processed zero. A qualified transform records authorized source and target and exact transform edition before staging. Same labels cannot be collapsed across scopes; activation requires owner readback.

### Integration

~~~text
Scoped datasets and approved transform
   ↓
Qualified pipeline binds stable dataset identities
   ↓
Artifact staging and target owner review
~~~

### Scalability

Stream records in fixed order with explicit batch frontier.

### Determinism

Pin transform and dataset generations; restart resumes original staged range.

### Resource safety

Isolate provisional artifacts and refuse ambiguous protected handoff.

### Errors

DatasetScopeMismatch, TransformNotRun, ActivationUnverified.

### Serialization

Source and target scoped IDs, transform edition, operation and stage.

### Testing

**Proposed; NotRun.** Two Books label a dataset Sales. Swapped target prevents activation; no-op legacy zero differs from a verified zero-row execution.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/data/src/pipelines/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `definition.rs.md`, `evidence/mod.rs.md`, `execution/mod.rs.md`, `lifecycle.rs.md`, `parameters.rs.md`, `planning/mod.rs.md`, `registry.rs.md`, `steps/mod.rs.md`, `triggers.rs.md`, `version.rs.md`. Expose ten planned pipeline descriptors; staged values and committed qualification remain distinct, preserving actual zero versus unknown. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the pipelines module surface contract for Data `pipelines`. The planned target `src/pipelines/mod.rs` appears in the [pinned master](../DATA-DESIGN.md) at source line 343.

### Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

### Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Expose the mapped local interfaces: `definition.rs`, `evidence/`, `execution/`, `lifecycle.rs`, `parameters.rs`, `planning/`, `registry.rs`, `steps/`, `triggers.rs`, `version.rs`. Loading a module does not activate permissions or change durable state. Keep the [existing flat module](pipelines.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized source batch and approved transformation edition
   ↓
pipelines module surface
   ↓
qualified warehouse query and reviewed consumers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible pipelines module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

Toy source rows have value zero, absent and invalid; stage all statuses distinctly, do not substitute zero for either absent or invalid, and retain prior qualified report until receipt.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d02`.
