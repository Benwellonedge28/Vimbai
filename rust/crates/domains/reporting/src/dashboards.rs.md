# dashboards.rs design contract

**Contract:** TRUST7-070 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/dashboards.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind each number to scoped source cut and coverage; missing not zero.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DashboardCoverageIncomplete stays labelled incomplete. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-070-A1

Confirmed empty interval and unavailable period are observably distinct. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Mark static dashboard layouts as layouts

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `686d3b5c1c67be7db0ef6f96f0e08d551f130208`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns display definition and compatible render; upstream services own data facts.

**Typed input and preconditions:** DashboardRevision, BookScope, snapshot, WidgetVersions and access policy.

**Required result:** Preserve baseline layout outputs; add independently scoped computed widgets with source cut and per-widget availability. Qualified totals require complete evidence and matching units.

**Failure/no-effect boundary:** Missing, restricted and unavailable widgets cannot be rendered as financial zero. Mismatched cuts prevent combined totals.

**Acceptance cases (NotRun):**

- B104-22-A: Custom widget layout round-trips without requesting analytics or implicitly publishing a report.
- B104-22-B: One widget load fails: a dependent total is Unavailable rather than a partial sum presented as complete.


## Dashboard placeholders versus posted and pending totals

### Ownership

This file owns scoped rendering of qualified dashboard measures and coverage.

### Does not own

This file does not own classifying accounting transactions or creating posting evidence.

### Invariants

Legacy load_dashboard returns fixed placeholder widgets; displayed nils are not measured zero. Protected cards show authoritative posted and pending measures separately, retaining exact source and entity identity evidence even when totals tie.

### Integration

~~~text
Qualified accounting measures, source identities and projection policy
   ↓
Dashboard placeholders versus posted and pending totals
   ↓
Dashboard and reporting review
~~~

### Scalability

Page measures against one entity and cutoff; partial coverage cannot assert complete totals.

### Determinism

Pin widget definition, approved source cut and receipt classification.

### Resource safety

Render only authorized cards and disclose no count or placeholder substitution for denied data.

### Errors

MeasureNotEvaluated, SourceEntityMismatch, CoverageIncomplete.

### Serialization

Widget ID, entity/cutoff, exact Money and verified/pending state with coverage reason.

### Testing

**Proposed; NotRun.** USD 100 posted plus separate USD 25 pending, never USD 125 posted. Swapped equal-value journals fail verification.
