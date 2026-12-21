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


## Candidate 116: future owner-local module boundary (design-only; NotRun)

The live flat source `src/treasury_reporting.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 807; direct owner-local child documentation verified: report_request.rs, report_scope.rs, report_basis.rs, report_snapshot.rs, cash_position_report.rs, liquidity_report.rs, cash_forecast_report.rs, foreign_exchange_report.rs, debt_portfolio_report.rs, funding_report.rs, counterparty_report.rs, risk_report.rs, policy_compliance_report.rs, sovereign_treasury_report.rs, consolidated_report.rs, report_reconstruction.rs. The migration is blocked until source, consumers and acceptance pass independently.

Report edition, source snapshot, scope, basis and independently observed financial state stay distinct; reconstruction is exact to published snapshot, not current data.

Proposed acceptance (NotRun): Report R cites snapshot A with USD 100 observed and EUR 50 restricted; snapshot B changes USD to 80. Reconstruct R from A and preserve both currencies without implicit conversion.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#s` (NotRun).

### Ownership

This file owns the treasury reporting module surface contract for Treasury `treasury_reporting`. The planned target `src/treasury_reporting/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 807.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `cash_forecast_report.rs`, `cash_position_report.rs`, `consolidated_report.rs`, `counterparty_report.rs`, `debt_portfolio_report.rs`, `foreign_exchange_report.rs`, `funding_report.rs`, `liquidity_report.rs`, `policy_compliance_report.rs`, `report_basis.rs`, `report_reconstruction.rs`, `report_request.rs`, `report_scope.rs`, `report_snapshot.rs`, `risk_report.rs`, `sovereign_treasury_report.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](treasury_reporting.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury reporting module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible treasury reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [S](../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
