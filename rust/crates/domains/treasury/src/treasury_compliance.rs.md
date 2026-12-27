# treasury_compliance.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The checks a treasury runs.

| Rule | Where it is tested |
| --- | --- |
| The first look at a company makes six checks, all waiting for a review | `the_first_read_seeds_the_six_default_checks_and_keeps_them` |
| Without checks there is no rate. It was a perfect one until 2026-12-27 | `a_report_over_no_checks_says_to_run_them_first_and_claims_no_failure` |
| The rate is over every check, reviewed or not | `a_report_counts_findings_and_carries_only_the_notes_that_exist` |
| A verdict it does not know is refused | `a_verdict_the_service_does_not_know_is_refused_with_the_list` |

**Contract:** TRUST9-107 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_compliance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate versioned approved controls against scoped evidence and keep unassessed independent from legal conclusions.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryControlEvidenceMissing does not pass. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-107-A1

Missing approval results in exception or unassessed under admitted config. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury compliance

### Ownership

This file owns Treasury compliance evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Show original scoped check status and source editions only; no compliance determination or certification from a successful read.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury compliance
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Replay unchanged list_checks response at original scoped cut and compare strengthened qualification independently. Remove one coverage source and report incomplete status rather than qualified zero. Expected: Show original scoped check status and source editions only; no compliance determination or certification from a successful read.


## Candidate 116: future owner-local module boundary (design-only; NotRun)

The live flat source `src/treasury_compliance.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 793; direct owner-local child documentation verified: compliance_requirement.rs, requirement_profile.rs, jurisdiction_profile.rs, regulatory_reference.rs, compliance_check.rs, compliance_evidence.rs, compliance_verdict.rs, compliance_finding.rs, remediation_reference.rs, compliance_history.rs, compliance_report_inputs.rs. The migration is blocked until source, consumers and acceptance pass independently.

Requirement profiles, external review findings and remediation records are inert source references; do not claim regulatory verdict from a matching label.

Proposed acceptance (NotRun): An assessment report references policy edition 1, but a requirement descriptor carries edition 2; show unresolved version and retain original assessment history.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#s` (NotRun).

### Ownership

This file owns the treasury compliance module surface contract for Treasury `treasury_compliance`. The planned target `src/treasury_compliance/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 793.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `compliance_check.rs`, `compliance_evidence.rs`, `compliance_finding.rs`, `compliance_history.rs`, `compliance_report_inputs.rs`, `compliance_requirement.rs`, `compliance_verdict.rs`, `jurisdiction_profile.rs`, `regulatory_reference.rs`, `remediation_reference.rs`, `requirement_profile.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](treasury_compliance.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury compliance module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible treasury compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
