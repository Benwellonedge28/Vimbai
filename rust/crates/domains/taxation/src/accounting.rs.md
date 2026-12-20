# accounting.rs design contract

**Contract:** TRUST8-116 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Produce authorized versioned assessment facts with exact Money, tax class, rule and period; Accounting owns posting classification.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxAccountingEvidenceMissing for mismatched source period. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-116-A1

Assessment valid for period A cannot act as evidence for B without qualified mapping. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Independent tax settlement application

### Ownership

This file owns qualified return balance and application evidence.

### Does not own

This file does not own moving funds, authority acceptance, assessment recognition or posting.

### Invariants

Preserve legacy file_return/pay_return labels as local statuses. Qualified balance changes only for independently observed payment applied by the owning authority to this exact obligation edition. An applied receipt cannot be used again under a different return or payment retry. Track confirmed payments not yet applied separately; a filed or accepted return need not be paid.

### Integration

~~~text
Tax obligation edition and qualified application receipt
   ↓
Independent tax settlement application
   ↓
Tax balance views and Accounting handoff
~~~

### Scalability

Group applied amounts at an explicit obligation revision with bounded streamed replay.

### Determinism

Bind original payment, application ID, jurisdiction, taxpayer, period and currency.

### Resource safety

Use exact Money and conditional claims on evidence; keep legacy and qualified balances distinguishable.

### Errors

ApplicationReceiptMissing, ScopeMismatch, ReceiptAlreadyApplied.

### Serialization

Exact assessed/observed/applied/outstanding values, currency, distinct receipt references and cutoff.

### Testing

**Proposed; NotRun.** For USD 10 due, USD 6 confirmed but unapplied leaves USD 10; after accepted application USD 4 remains; same receipt elsewhere changes nothing.
