# Ownership

This file owns acceptance for 1,536 newly specified Human Resources Rust targets against `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Human Resources remains design-only, not an implemented crate.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Existing [Payroll benefits](../payroll/src/benefits.rs) covers plans, unique enrolment, leave movements and running balances with Money-shaped quantities and fixed two-decimal responses. Keep valid legacy reads and writers during migration. Validate exact duration, plan IDs, effective periods and source movements before switching any route to HR; never dual-write balance authority. [Accounting payroll](../accounting/src/payroll.rs) consumes already calculated pay and owns the recognition interface, not the remuneration formula. [Departmental](../departmental/DEPARTMENTAL-DESIGN.md) owns organization structure. Identity and Security independently qualify account identity and grants; employment is not authorization.

# Integration

```text
repository-pinned Payroll, Accounting and Identity evidence
   ↓
Human Resources qualification and migration
   ↓
authority, labour and payroll consumers
```

Implement stable scoped identity, authority and effective-time foundations; then approved employment and time, leave and benefits, money handoffs, disclosure and controlled migration.

# Scalability

No semantic limit is imposed on legitimate HR history. Exercise 501+ owned synthetic records through bounded scopes, stable cursors and protected disclosure controls.

# Determinism

Freeze time basis, cutoff, exact approved time, scoped assignment, contract edition and source evidence. Prior closed payroll references remain unchanged after corrections.

# Resource safety

Use safe Rust and inert synthetic staff records. No live accounts, hiring decisions, medical evaluation, external notifications, actual postings or settlement in fixtures.

# Errors

Record Pass, Fail, Blocked and NotRun independently. Existing baseline tests do not implement or qualify this crate.

# Serialization

Fixture evidence carries exact quantity and unit, source ID, revision, scope and explicit status. Do not serialize real medical, candidate or compensation evidence into verification artifacts.

# Testing

## Handoff qualification

Case G retains the closed 24-hour payroll at USD 240, and a separately approved 26-hour correction at the same rate yields a USD 20 adjustment proposal without creating settlement or posting proof. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## A

**NotRun.** Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.

## B

**NotRun.** An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.

## C

**NotRun.** A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period.

## D

**NotRun.** A worker scheduled for 8 hours records 7 approved hours. Payroll gets 7. If a later independently approved correction adds 1 hour after cutoff, it creates a separate adjustment request, not an edited payroll run.

## E

**NotRun.** With 2.50 days held, 0.75 days requested has no consumption effect. Approved consumption leaves 1.75 days; duplicate delivery leaves that value unchanged. Missing quantity is not zero.

## F

**NotRun.** One eligible worker enrolls for January; a duplicate overlapping request is rejected, a later non-overlapping enrolment is allowed. Deduction does not prove coverage or fund receipt.

## G

**NotRun.** Booked hours rise from 24 to 26 at USD 10/hour after close. Keep USD 240 gross unchanged in the original run and request a separate USD 20 gross adjustment through Payroll. Neither request proves settlement or posting.

## H

**NotRun.** A resignation is acknowledged for a future date. The acknowledgment neither revokes access nor creates final pay. On actual exit, require separate access and settlement receipts, preserving prior working records.

## J

**NotRun.** A worker completes an internal training course but the role needs a separately verified unexpired credential. Do not mark the worker qualified until that evidence is supplied.

## K

**NotRun.** An allegation is filed and an independent review is pending; the worker's status and pay remain unchanged. An unauthorized manager cannot retrieve the case title or facts.

## L

**NotRun.** A roster receives a limited fitness restriction and expiry, but no diagnosis or confidential incident narrative. A lapsed approval must be reassessed by the qualified owner.

## M

**NotRun.** A role profile requires a time-limited credential. Changing sector profile revision must not reinterpret a historic assignment; a new unverified credential flags human review rather than effect.

## N

**NotRun.** Previously authorized reviewer loses access after an export is staged. Retry at delivery is denied and reveals no protected record names, counts or private document links.

## P

**NotRun.** A forecast calls for 11 filled positions while 9 appointments are qualified. Report 9 observed and 2 projected gap; missing attendance does not mean absence or cause adverse action.

## Q

**NotRun.** An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.

## R

**NotRun.** Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official.

## S

**NotRun.** Two legacy balances of 1.75 are described with different or absent units. This does not prove equality; cutover blocks the ambiguous record and the legacy route remains active.

## T

**NotRun.** Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision.

## W

**NotRun.** Benchmark 501 synthetic worker/time records with controlled budgets and stable exact coverage. A partial benchmark never proves correctness, legal compliance or production readiness.
