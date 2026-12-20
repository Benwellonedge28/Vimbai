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
