# lib.rs design contract

**Contract:** TRUST7-072 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose protected preview, authoritative evidence and authorized release independently.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportingCapabilityDenied checks export separately from view. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-072-A1

Preview-capable reader cannot disseminate report. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Expose capability without promising authority

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a048bd0f84e52d6bbff43033615d3b1b200d6fed`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns orchestration; Accounting interprets; Calculations computes; Documents renders; Runtime executes.

**Typed input and preconditions:** RequestedCapability, BookScope, interface revision and matching owner evidence.

**Required result:** Keep existing exports. Register explicit new qualification capabilities only when their owner receipt path is wired, tested and versioned; read-only views cannot mutate ledger.

**Failure/no-effect boundary:** Named Rust module and registered route do not establish successful protected publication or dispatch.

**Acceptance cases (NotRun):**

- B104-23-A: Legacy consumers keep reports, automation, distribution and dashboards surface.
- B104-23-B: Legacy response-only operation cannot satisfy a caller requiring immutable publication receipt.


## Report completeness at the crate boundary

### Ownership

This file owns the public compatibility boundary between report request, dashboard presentation and independently qualified report reads.

### Does not own

This file does not own source aggregation, financial qualification, issuance approval or document rendering.

### Invariants

Keep current dashboard nil placeholders as unknown and report-request success as request evidence only. A qualified aggregate becomes Complete only when every page is checked at one scoped snapshot. No non-reporting consumer may infer zero from absence of figures.

### Integration

~~~text
Frozen report query and scoped source pages
   ↓
Report completeness at the crate boundary
   ↓
Dashboard and report API readers
~~~

### Scalability

Page by stable snapshot cursor; a complete 501-row fixture must not stop after a legacy page cap.

### Determinism

Pin snapshot and query identity, and reject cursor reuse after the report filter changes.

### Resource safety

Drop incomplete materialization on cancellation without deleting a previous issued edition.

### Errors

IncompleteCoverage; ScopeChanged; QueryMismatch.

### Serialization

Carry interface revision, source cut, query ID, completeness state and distinct unknown versus explicit zero.

### Testing

**Proposed; NotRun.** A failed second page over 501 eligible records cannot publish a zero or complete dashboard. Resume at the original cut and obtain exactly 501; a fresh filter rejects the original cursor.

Provenance: pinned owner source, line 23; original design case `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#B`.
