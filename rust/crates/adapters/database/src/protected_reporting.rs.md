# protected_reporting.rs design contract

**Contract:** TRUST7-020 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/protected_reporting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind report commit to qualified exact scope, cut and completeness.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportCoverageIncomplete prohibits completed receipt. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-020-A1

Drop required source before generation; no certified total, exact-cut retry matches reference. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Missing snapshot rows must not silently qualify

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `81bf89fb7ac789e07b1f8e1ce24f77ce6833f9a5`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Database provides bounded scoped source facts; Reporting builds manifest.

**Typed input and preconditions:** Supported ReportSelection, exact Scope, MVCC token or equivalent cut, expected row families, nonzero byte/record budgets.

**Required result:** Retain current boundary probes and selector rules. A protected publication consumes a replayable snapshot receipt binding completeness, cut and selection; exhaustion returns failure, not truncated rows plus success.

**Failure/no-effect boundary:** One missing family, incomplete scan or payload exceeding budget withholds snapshot and publication receipts. Snapshot-only success does not publish.

**Acceptance cases (NotRun):**

- B104-26-A: Budget 10 with 11 eligible rows returns budget error, not render with the first ten.
- B104-26-B: Book A snapshot used for Book B is rejected before rendering even with identical record IDs and totals.


## Reject incomplete protected snapshots before pagination

### Ownership

This file owns the budget gate for a complete protected reporting selection.

### Does not own

This file does not own report policy, authorization after revocation, or client cursor issuance.

### Invariants

A record-count probe beyond the bound or missing serialized row properties refuses completeness. A partial result must not be signed off as a complete report or reclassified as an empty valid report.

### Integration

~~~text
Scoped reporting query and provider probe rows
   ↓
Reject incomplete protected snapshots before pagination
   ↓
Qualified report snapshot reader
~~~

### Scalability

Use execution budgets for bytes and row probes; a rejected oversized selection can be narrowed explicitly, not silently truncated.

### Determinism

Evaluate every returned row against the frozen query selection and configured budget; sorter ties do not alter completeness.

### Resource safety

Checked conversions must reject unrepresentable query budgets before contacting the provider. Never return partially qualified hidden rows.

### Errors

Separate invalid provider budget from conflict due to oversized or incomplete response.

### Serialization

Retain explicit selection and cutoff metadata separately from content; missing serialized properties never encode a zero-row snapshot.

### Testing

Proposed; NotRun. Under cut A inject one probe past the allowed record count or one row without serialized properties. Require no qualified snapshot or cut-B fallback; for any retry after revocation require denial before exposing rows.

Provenance: pinned owner source, line 36; original design case `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#DB110-11`.
