# reporting_http.rs design contract

**Contract:** TRUST9-018 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/reporting_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Test protected report exact cut, Money and scope with independent source completeness oracle.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportingHttpFixtureIncomplete cannot certify total. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-018-A1

Missing source prevents qualified report, denied no row/count. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Keep legacy report echo separate from protected publication

[Review scope](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8fc1033f76415f50fb35c35f30f4e2b3a1ca2b48`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API adapter selects profile; Reporting owns persisted revision.

**Typed input and preconditions:** RequestId, BookScope, RequestedPeriod, ReportDefinitionRevision and explicit Profile.

**Required result:** Existing endpoint keeps its request echo and no-worker schedule semantics. Protected requests return a typed ticket via a versioned surface; Published requires durable revision and verified bytes.

**Failure/no-effect boundary:** A response, mock response, or legacy schedule must not assert worker acceptance, document generation or release.

**Acceptance cases (NotRun):**

- B104-01-A: Legacy request returns existing shape and no report artifact receipt.
- B104-01-B: Protected runner accepts a command but aborts before release: polling returns Scheduled or Failed, never Published.


## Reconciled implementation contract: Generated plus placeholder is request echo, not report publication

### Ownership

This file owns Own proposed distinction tests for the fixed date trial balance request and related legacy scheduler echo.

### Does not own

This file does not own filesystem publication, email send, live scheduler, authorizations, or financial posting.

### Invariants

Pinned fixture returns generated and placeholder true with synthetic timestamp ID, and schedule fixture returns active and placeholder true. These pairs preserve legacy output but do not demonstrate an artifact, delivered report or a scheduler run.

### Integration

~~~text
Fixed trial_balance and cash_flow request fixtures with no file or external provider
   ↓
Generated plus placeholder is request echo, not report publication
   ↓
Reporting ID/status consumers and artifact-bound readiness tests
~~~

### Scalability

Use two deterministic inert route tests and independent absence checks rather than polling a service

### Determinism

Freeze request as-of and form IDs; distinguish generated response from a separate versioned durable artifact receipt

### Resource safety

No actual generation, export, schedule creation or recipient delivery outside isolated test harness

### Errors

Missing artifact receipt means not evidenced, distinct from report generation failure

### Serialization

Preserve booleans, IDs and legacy status strings; a new qualified publication status requires a new evidence field/version

### Testing

**Proposed; NotRun.** Extend the archived protected-publication boundary with a no-artifact test: generated+placeholder and active+placeholder remain verbatim, neither establishes publication or auto-run. NotRun.
