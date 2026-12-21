# Ownership

This file owns acceptance for 1,749 newly specified Public Finance Rust targets against `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Public Finance remains design-only; this handoff does not change existing crates.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

The current [Budgeting appropriation control](../budgeting/src/appropriation_control.rs) tracks approved, committed and spent figures. It preserves legacy behavior such as spending beyond commitment driving committed amount negative. Preserve responses for compatible readers but require qualified exceptions and atomic controls in future public-finance routes. The current [Treasury fiscal position](../treasury/src/sovereign_treasury.rs) replaces the country record when a new fiscal year is supplied. Keep legacy readers available; new authority and snapshot records must preserve year, currency, scope and historical lineage. Never implement a parallel engine for balances, cash movements or accounting.

# Integration

```text
repository-pinned owner behavior and isolated synthetic authority fixtures
   ↓
Public Finance reconciliation and qualification
   ↓
Budgeting, Treasury, Accounting, Ledger Services and sovereign oversight
```

Sequence: enactment/authority and fiscal dates; Budgeting and Treasury handoffs; atomic reservations and replay; approved datasets and disclosure; compatibility migration. Never turn clarification of software behavior into legal advice.

# Scalability

No semantic limit is imposed on authorized fiscal records. Include 501+ fixture records and enforce scoped continuation with no silent truncation.

# Determinism

Freeze original institution/Book IDs, authority edition, effective interval, fiscal years, exact currency, verification receipts and sequence before replay.

# Resource safety

Use safe Rust, synthetic evidence, data minimization and separately qualified operators. No external payments, approvals or production writes occur in tests.

# Errors

Record Pass, Fail, Blocked and NotRun separately. Existing tests and checksums do not implement, qualify or approve the public-finance crate.

# Serialization

Version scenario inputs and exact decimal strings, fiscal basis, stable original operation, confidence/coverage status and independent receipt evidence.

# Testing

## Handoff qualification

Keep enactment, release and commitments distinct at the same approved edition. Under case B an enacted USD 100 with USD 60 released must refuse a USD 70 commitment; a later USD 20 amendment does not revise the earlier result. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## A

**NotRun.** A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference.

## B

**NotRun.** An authority of USD 100 is enacted but only USD 60 released. A USD 70 commitment cannot proceed on that allotment; a separately enacted USD 20 increase changes only the later approved edition.

## C

**NotRun.** With USD 100 authority and USD 70 already committed, a new USD 40 reservation is declined. For an eligible USD 30 spend drawn from the initial commitment, proposed outcome moves USD 30 from committed to spent; availability remains USD 30. Retry changes neither amount.

## D

**NotRun.** An emergency instrument allows a specific purpose until a fixture deadline. Same amount under another purpose or after that deadline is rejected, while preserved earlier evidence remains verifiable.

## E

**NotRun.** A USD 100 restricted grant allocates USD 60 and USD 30 to two eligible programmes; USD 10 remains unassigned. Without recipient evidence the outgoing USD 60 stays unconfirmed and cannot be recorded as received.

## F

**NotRun.** An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application.

## G

**NotRun.** USD 100 available and EUR 100 restricted remain separately scoped amounts; neither sums to 200 available nor permits a draw. A guarantee trigger remains exposure until the owner qualifies actual liability.

## H

**NotRun.** Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred.

## J

**NotRun.** A planned 100 deliveries and qualified evidence for 73 produce 73 observed, with a separately marked coverage gap. No claim of achieved target and no individual beneficiary details in a public summary.

## K

**NotRun.** Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes.

## L

**NotRun.** A guarantee estimate spans USD 5–15 under an approved stress input while no trigger is evidenced; report only projected range and existing exposure, never an actual liability of USD 10.

## M

**NotRun.** Query 501 eligible records over multiple pages while new records arrive. Original snapshot gives 501 exactly; an interrupted query is incomplete, never a certified zero.

## N

**NotRun.** An appropriation approval is recorded but no durable spending receipt exists. Oversight records approved authority and unverified posting separately; a valid source attachment does not prove a complete trail.

## P

**NotRun.** A citizen budget renders from a draft aggregate without donor details. No authorization is created. A revoked recipient cannot retrieve an old export and an issued report is not delivered until independent evidence exists.

## Q

**NotRun.** Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected.

## R

**NotRun.** Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged.

## T

**NotRun.** In a fixture an approval and a budget reservation exist but no eligible verified posting has occurred. Cross-crate output preserves each separate state; only independently backed receipts may qualify the associated effect.

## W

**NotRun.** Track 501 qualified authority lookups with explicit budget and complete evidence. Cancellation returns partial progress without implying fiscal eligibility.
