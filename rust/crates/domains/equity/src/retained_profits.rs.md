# retained_profits.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Profit kept in the company.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every record | Not tested in this file; the reading itself is tested in the database part |

**Contract:** TRUST8-075 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/retained_profits.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

View exact opening, qualified profit and disbursement movements at one cut under policy; no payout instruction or cash custody.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RetainedProfitCutMismatch prevents qualified balance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-075-A1

Dividend intention cannot reduce certified retained value without accepted source evidence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Dividend settlement by declaration and beneficiary

### Ownership

This file owns qualified interim dividend settlement and residual display.

### Does not own

This file does not own payment execution, access or account selection.

### Invariants

Legacy pay_interim_dividend writes paid status and journal text. The qualified view preserves declaration and requires authorized application of independently verified settlement to the exact beneficiary and entitlement installment. Keep settled, posted and still owed separate; one bank receipt or waiver cannot be counted twice.

### Integration

~~~text
Dividend entitlement edition and settlement evidence
   ↓
Dividend settlement by declaration and beneficiary
   ↓
Retained profits and dividend reporting
~~~

### Scalability

Track qualified amounts by beneficiary and declaration cut; incomplete coverage cannot mark fully paid.

### Determinism

Freeze beneficiary and installment refs, currency and receipt identities; never join by amount alone.

### Resource safety

Use exact Money, scope access to entitled readers and keep provider observation inert.

### Errors

MissingSettlement, BeneficiaryMismatch, UnpostedJournal.

### Serialization

Declaration, beneficiary, gross entitlement, applied amount, outstanding and independent posting receipts.

### Testing

**Proposed; NotRun.** USD 100 marked paid in legacy, independently verified USD 60 applied to correct beneficiary: USD 40 remains. Same-value receipt for another beneficiary changes nothing.
