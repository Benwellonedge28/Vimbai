# benefits.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Benefits and leave of staff.

| Rule | Where it is tested |
| --- | --- |
| Leave carries on from the person's last accrual, however many the Book holds | Not tested in this file; the reading itself is tested in the database part |
| A leave balance that cannot be read is an error; the balance began at zero before | Not tested in this file; `amount_on` itself is tested in the database part |

**Batch 058 implementation handoff reconciliation.** Retain the existing benefits/enrollment/leave behavior; eligibility and accrued leave do not certify payroll earnings, deductions or payment. See [operation contracts](../../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-081 · **Owner lane:** Payroll · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payroll/src/benefits.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record authorized worker, employer, benefit edition and effective interval; consume qualified eligibility and valuation facts.

## Boundary and compatibility

Payroll owns approved outcome facts, not money movement or posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BenefitEligibilityUnresolved leaves finding provisional. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-081-A1

Expired eligibility before final approval gives no completed deduction or liability claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Version benefit eligibility and leave evidence

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `517cf4a491b31761fe3e82abc00bd51f0fc2312d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payroll benefit/leave owner

**Typed input and preconditions:** Book, employee, plan revision/basis, effective date, leave kind and exact units; pinned active kind validation, own-plan enrollment, duplicate refusal and leave balance by employee/kind..

**Required result:** Keep enrollment and leave lineage independent from money. Active plan/rate becomes qualified deduction input only when contribution basis and actual eligibility verified.

**Failure/no-effect boundary:** No duplicate enrollments/withholding and no automatic cash from leave balance. Unsupported kind refuses.

**Acceptance cases (NotRun):**

- B115-10-A: Authorized prior days2 plus earned1.5 minus used0.25 yields 3.25 days, not money.
- B115-10-B: Foreign-Book plan and active rate without basis both yield no qualified enrollment/deduction effect respectively.


## Benefit enrollment intervals and eligibility

### Ownership

This file owns scoped internal employee-plan admission.

### Does not own

This file does not own provider coverage, payments, or employment.

### Invariants

Keep existing active response as compatibility. Qualified enrollments require current employment, plan edition and guarded non-overlap of effective intervals. Closed prior interval does not block fresh qualified admission. Deductions are not provider settlement.

### Integration

~~~text
Scoped employment and plan intent
   ↓
Benefit enrollment intervals and eligibility
   ↓
Benefits/Payroll review
~~~

### Scalability

Check complete interval frontier, not recent rows.

### Determinism

Pin plan/worker revisions and half-open interval.

### Resource safety

Reject overlapping scoped enrollments conditionally.

### Errors

PlanScopeMismatch, IntervalOverlap, CoverageUnverified.

### Serialization

Employee and plan IDs, effective interval, separate coverage and operation.

### Testing

**Proposed; NotRun.** January active plus overlapping January admission conflicts; February after close can qualify, not provider coverage.
