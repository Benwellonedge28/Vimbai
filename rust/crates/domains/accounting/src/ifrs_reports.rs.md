# ifrs_reports.rs design contract

**Contract:** TRUST7-047 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ifrs_reports.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Qualify named profile and policy edition, report bounds and completeness without claiming universal compliance.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportingEditionUnsupported for unqualified mandatory rule. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-047-A1

Missing mandatory disclosure marks coverage incomplete, not compliant. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Bind approval to an immutable disclosure revision

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8d871d6b026b1c41d8b7bef19c02a15997f175ee`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns qualified approval; storage owns atomic revision and approved actor proof.

**Typed input and preconditions:** ExpectedReportRevision, original BookScope, immutable NoteRevisions in stable order, ContentsDigest, authenticated ApproverDecision and OperationId.

**Required result:** Commit note records plus index in one revision or publish a single immutable supersession only after both are verified. Approve only the named immutable report digest; event and receipt commit together.

**Failure/no-effect boundary:** Pinned note create and report index update are separate, and legacy approval reads approved_by from payload. Neither establishes protected atomicity or authenticated authority.

**Acceptance cases (NotRun):**

- B104-08-A: Process failure after staging note but before index commit leaves approved revision unchanged and resume by same operation.
- B104-08-B: Concurrent author creates revision B while A approval is submitted; A remains separate history and B is not approved by A.


## Report approval bound to covered edition

### Ownership

This file owns financial report revision and evidence coverage for approval.

### Does not own

This file does not own granting reviewer eligibility, sending reports, or changing Ledger entries.

### Invariants

Legacy approve_report writes named status for draft/reviewed. Qualified approval binds the exact report edition, completeness manifest and current reviewer authority. Equal debit/credit totals are insufficient; verify the named journal frontier and included line relationships. Subsequent content or basis changes produce a new edition awaiting review.

### Integration

~~~text
Complete scoped financial report and owner coverage manifest
   ↓
Report approval bound to covered edition
   ↓
Authorized review and publication intake
~~~

### Scalability

Page complete line linkage over one approved scope rather than balancing partial aggregates.

### Determinism

Freeze report bytes, basis revision, ledger cut and reviewer decision before approval.

### Resource safety

Preserve old approved edition and require fresh authority with revised content; no automatic publication.

### Errors

CoverageIncomplete, ReportRevisionChanged, ReviewUnverified.

### Serialization

Report and edition IDs, cutoff, coverage manifest reference, decision and publication states separately.

### Testing

**Proposed; NotRun.** Balanced totals that omit a required balanced USD 20 posting are incomplete; approving the full older edition cannot authorize a later edited edition.
