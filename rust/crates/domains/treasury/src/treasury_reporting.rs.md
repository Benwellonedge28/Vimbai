# treasury_reporting.rs design contract

**Contract:** TRUST9-110 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_reporting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Align exact-cut cash, exposures, debt and reconciliation sources; document excluded/unqualified data.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryReportCutInconsistent blocks finalized net liquidity. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-110-A1

Noncomparable frontiers yield incomplete rather than assembled total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Identify selected portfolio versus full-book cut

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9516b98fedb1e28f4d7cfc6e35d59963994c3881`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Treasury prepares positions, Reporting publishes with scope labels.

**Typed input and preconditions:** BookScope, CollectionScope, immutable position revisions, completeness receipt, FX quotes and explicitly disclosed exclusions.

**Required result:** Preserve currency groups and native exposures, and only give consolidated FullBook label if completeness evidence covers expected position families. Partial results can be named SelectedPositions.

**Failure/no-effect boundary:** Do not turn absence into zero average or broader completeness. A report that combines currencies needs separately qualified quotes.

**Acceptance cases (NotRun):**

- B104-27-A: No eligible positions produces no average, not a measured zero-rate average.
- B104-27-B: Two selected balances are reportable as SelectedPositions but fail qualification as FullBook without matching coverage evidence.


## Resolve report source boundaries

### Ownership

This file owns Scoped Reporting payload with completeness.

### Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

### Invariants

Report assembly is not approval or publication.

### Integration

~~~text
Treasury read views and report cut
   ↓
Resolve report source boundaries
   ↓
Authorized advisory and original-record evidence readers
~~~

### Scalability

Page scoped inputs at a pinned cut; separate coverage from returned count.

### Determinism

Pin typed roles, owner revision, scope and input evidence; preserve original history.

### Resource safety

Bound retained inputs and computation by authorized resource budgets; return no qualified result from partial coverage.

### Errors

ScopeMismatch, InvalidEvidence, EvidenceIncomplete or SourceRevisionConflict.

### Serialization

Preserve typed Money, relationships, coverage, and qualifiers without fuzzy name matching.

### Testing

**Proposed; NotRun.** Incomplete coverage must not be interpreted as verified liquidity. Module-specific invariant: Report assembly is not approval or publication.
