# reports.rs design contract

**Contract:** TRUST7-073 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Freeze exact authorized source cut, period, chart and policy; issue reproducible evidence without restating history.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportCutUnavailable cannot certify total. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-073-A1

Two equal-input runs match; later journal cannot mutate first issued view. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Keep compatibility echoes apart from publication

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `15ad171a4c4b1b28b2b6eff6e0dcb8dbc22833f1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting composes publication; Documents owns actual bytes.

**Typed input and preconditions:** Scoped Request, ReportDefinitionRevision, ReportRevision, SnapshotReceipt, render profile and approval policy.

**Required result:** Keep legacy generate/schedule response fields; qualified export exposes only manifest-approved readback-verified bytes. Snapshot and render profile determine immutable artifact identity.

**Failure/no-effect boundary:** Legacy request echo cannot be evidence. Mixed cuts or render failures leave publication absent, with no accessible staged artifact.

**Acceptance cases (NotRun):**

- B104-19-A: Legacy active schedule response produces no durable occurrence or protected publication.
- B104-19-B: Source advances during render: the result remains pinned to the admitted cut or refuses, never mixing both cuts.


## Preview generation requires an acyclic definition and completed render

### Ownership

This file owns report preview generation and qualification of its produced artifact.

### Does not own

This file does not own ledger interpretation, approval, issuance or dispatch.

### Invariants

Legacy generated returns a placeholder URL and no document. Protected preview validates the pinned report definition and rejects dependency cycles before accessing data; successful preview carries immutable definition and artifact references but no approval.

### Integration

~~~text
Validated report definition, authorized input references and selected scope
   ↓
Preview generation requires an acyclic definition and completed render
   ↓
Preview UI and owner review
~~~

### Scalability

Bound definition graph and render budgets; resource exhaustion is not an empty verified result.

### Determinism

Pin definition revision, graph order and supplied cutoff; retry does not mint a new approved edition.

### Resource safety

Reject protected preview before source reads on invalid definition scope; keep unpublished artifacts inaccessible.

### Errors

DependencyCycle, DefinitionUnqualified, PreviewIncomplete.

### Serialization

Definition/revision, scoped input cut, artifact identity and preview state; keep unsupported legacy URL unqualified.

### Testing

**Proposed; NotRun.** An acyclic draft renders preview but not approval. A-to-B-to-A rejects before any source read and produces no artifact.
