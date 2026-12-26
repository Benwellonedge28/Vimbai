# npo_scale.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Branches and size bands of a non-profit organisation.

| Rule | Where it is tested |
| --- | --- |
| The total of the organisation is head office and every branch | Not tested in this file; `amount_on` itself is tested in the database part |
| A revenue that cannot be read still puts the organisation in the lowest band, on purpose, so that it always has one | Not tested in this file |

**Contract:** TRUST9-062 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/npo/src/npo_scale.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Validate explicit classified scheme and authoritative denominator/period; preserve unknown class for unavailable missing evidence.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpoScaleInputsIncomplete never maps to lowest class by default. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-062-A1

Exact boundary classifies once; missing denominator returns undetermined. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Recurring pledge receipt installments

### Ownership

NPO owns pledge schedule and the scoped observed-gift application history.

### Does not own

It does not own external funds transfers, payer custody or Accounting recognition/posting.

### Invariants

Keep historical recurring pledge behavior explicitly legacy: a due record can create a donation and receipt without independent cash evidence. A qualified route tracks due, observed, applied and receipt-issued separately. Match each actual receipt to the exact installment, donor scope, restriction and currency. Accept partial confirmed value only once, keep outstanding remainder, and keep overpayments unapplied for explicit review. Advancing the schedule may not erase older unpaid installments.

### Integration

~~~text
Pledge installment and independently observed contribution
   ↓
NPO installment matching and receipt eligibility
   ↓
Restricted fund review and Accounting intake
~~~

### Scalability

Use scoped installment pagination and exact outstanding totals; incomplete evidence cannot report full collection.

### Determinism

Use stable pledge/occurrence, original bank/gift evidence, classified restriction and amount/currency. Replaying the same evidence cannot create another receipt.

### Resource safety

Use safe Rust, minimal donor references and explicit privacy scope before emitting a receipt or report.

### Errors

ReceiptUnverified, RestrictionMismatch, DuplicateEvidence and ExcessUnapplied do not qualify full collection.

### Serialization

Carry installment ID, expected/observed/applied money, restriction revision and external evidence/workflow references separately from receipt issuance.

### Testing

**Proposed; NotRun.** Due USD100, independently observed USD30: keep USD70 outstanding and issue at most one receipt for USD30. A repeated observation adds no receipt. Schedule advancement does not erase the residual.
