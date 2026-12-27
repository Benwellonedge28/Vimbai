# treasury_risk.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Exposures, scenarios and the risk overview.

| Rule | Where it is tested |
| --- | --- |
| The value at risk grows with the square root of the days, taken to 34 digits | `var_over_two_days_scales_by_the_square_root_of_two` |
| It is for a whole number of days, at least one | `var_refuses_a_holding_period_of_no_days` |
| The overview adds up every exposure | Not tested in this file; the reading itself is tested in the database part |

**Contract:** TRUST9-111 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_risk.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Supply scoped exposure evidence to qualified risk analysis owner without duplicating mathematical risk models.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryRiskModelUnqualified prevents complete result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-111-A1

Omitting material borrowing currency blocks certification. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury risk

### Ownership

This file owns Treasury risk evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Separate historical result label from sufficient independent input coverage, objective and horizon; absence of a verified calculation is not zero risk.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury risk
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Replay unchanged list_var_results response at original scoped cut and compare strengthened qualification independently. Remove one coverage source and report incomplete status rather than qualified zero. Expected: Separate historical result label from sufficient independent input coverage, objective and horizon; absence of a verified calculation is not zero risk.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/treasury_risk.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 733; direct owner-local child documentation verified: exposures/mod.rs, measurement/mod.rs, stress_testing/mod.rs, monitoring/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Risk root exposes exposures, measurements, stress scenarios and observation coverage independently; hypothetical output never substituted for sourced observed state.

Proposed acceptance (NotRun): Scenario and measured result share nominal value; one is supplied hypothetical and one observed with evidence reference. Reader returns two labeled results and no treasury operation.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#p` (NotRun).

### Ownership

This file owns the treasury risk module surface contract for Treasury `treasury_risk`. The planned target `src/treasury_risk/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 733.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `exposures/`, `measurement/`, `monitoring/`, `stress_testing/`. Import is inert and cannot approve or move money. Keep the [existing flat module](treasury_risk.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury risk module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible treasury risk module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P](../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
