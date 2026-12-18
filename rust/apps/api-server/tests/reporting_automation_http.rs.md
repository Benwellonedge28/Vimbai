# reporting_automation_http.rs design contract

**Contract:** TRUST9-017 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/reporting_automation_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Observe schedule authorization separately from report execution and disclosure.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomatedReportLeakage fails qualification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-017-A1

Revoke scope during computation and see zero protected output or substituted schedule grant. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Verify each automation handoff independently

[Review scope](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7b30e3e6e5d17569dfb0522ce7e84407c200b43b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns schedule; job backend owns attempts; delivery service owns delivery evidence.

**Typed input and preconditions:** ScheduleRevision, OccurrenceId, ReportRevision, JobAttemptId and optional DeliveryReceipt.

**Required result:** Test persisted schedule separately from claimed attempt, document materialization, publication and actual delivery. Default missing status remains unknown, not success.

**Failure/no-effect boundary:** Legacy recorded sending is not dispatch proof. This specification does not authorize any external dispatch.

**Acceptance cases (NotRun):**

- B104-02-A: A worker records an attempt and fails before artifact write; published count remains zero.
- B104-02-B: Publishing a report without a configured approved destination is allowed internally but not Delivered.
