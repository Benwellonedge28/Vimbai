# debt_management.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Loans, and how each is paid back.

| Rule | Where it is tested |
| --- | --- |
| A loan can say when it is first paid; its schedule then has a day for each payment | `a_loan_first_paid_on_the_31st_is_due_on_the_last_day_of_shorter_months` |
| Every payment is in whole cents, the last one clears what is left, and the lines add up to the loan | `a_loan_pays_down_month_by_month_and_lands_on_nothing` |
| Without interest the loan is split evenly | `a_loan_at_no_rate_is_the_principal_split_evenly`, `a_zero_rate_pays_the_principal_down_over_the_term` |
| The loans kept and the live calculator use the same schedule | `a_schedule_ends_at_nothing_owed_and_never_below_it` |

**Contract:** TRUST9-100 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/debt_management.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume qualified contract/schedule revisions, separate modeled versus settled obligations, no independent liabilities authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DebtScheduleRevisionStale leaves historical view unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-100-A1

New approved schedule fences older projection from being current. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Debt management

### Ownership

This file owns Debt management evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Read exact original observed liability edition, maturity window and current-currency roles; later refinancing proposals do not rewrite prior fiscal reads.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Debt management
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile. Additional module case: Replay unchanged list_loans response at original scoped cut and compare strengthened qualification independently. Advance fiscal edition and preserve the requested historical cut. Expected: Read exact original observed liability edition, maturity window and current-currency roles; later refinancing proposals do not rewrite prior fiscal reads.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/debt_management.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 532; direct owner-local child documentation verified: portfolio/mod.rs, servicing/mod.rs, refinancing/mod.rs, analysis/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Debt management root distinguishes portfolio, scheduled servicing, proposed refinancing and analysis metadata as independent owner surfaces. Equal amounts do not qualify same obligations.

Proposed acceptance (NotRun): Fixture two debt records share lender label and amount but different IDs; plan P references one and servicing observation references the other. Root presents both without merging or classifying a debt as discharged.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#m` (NotRun).

### Ownership

This file owns the debt management module surface contract for Treasury `debt_management`. The planned target `src/debt_management/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 532.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `analysis/`, `portfolio/`, `refinancing/`, `servicing/`. Import is inert and cannot approve or move money. Keep the [existing flat module](debt_management.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
debt management module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible debt management module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [M](../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
