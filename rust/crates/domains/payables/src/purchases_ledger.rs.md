# purchases_ledger.rs design contract

**Contract:** TRUST6-046 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project exact purchase obligation and separate observed settlement evidence; retain links to original owner receipts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayablesMatchAmbiguous remains unsettled. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-046-A1

Equal values against two vendor IDs cannot match by amount alone. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep observed discount separate from payable movement

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `09370238ad9837788e6b59136d6009787599f39f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payables and ledger effect owner

**Typed input and preconditions:** Book, Supplier, Bill, classified MovementKind, rate basis and exact owner receipt; pinned legacy invoice adds and debit note/payment reduce, some labels do not move balance..

**Required result:** Qualified application consumes remaining native bill and durable proof once; retain legacy arithmetic and shown tolerance separately.

**Failure/no-effect boundary:** Raw label, amount, or overage cannot authorize settlement.

**Acceptance cases (NotRun):**

- B114-09-A: Invoice USD100 and qualified applied USD30 leaves USD70.
- B114-09-B: Legacy discount USD10 with no movement cannot masquerade as posted debit note.


## Consumption of partial acceptance evidence

### Ownership

Payables owns eligible purchase-match proposals, stable supplier obligations and the balance disposition.

### Does not own

It does not own Inventory acceptance, unit conversion, Accounting recognition, posting or money transfer.

### Invariants

Link each bill-line proposal to the precise purchase line and unconsumed qualified [Inventory acceptance deltas](../../inventory/docs/PAYABLES_INTEGRATION.md#receipt-line-eligibility-and-held-quantities). Validate same Book, supplier and terms edition plus exact unit/currency. Use only independently approved qualified match consumption to reduce available evidence. Two competing bill lines cannot consume the same receipt quantity. Held/disputed quantities remain visible but not match-qualified. Neither partial admission nor recorded payment observation reduces outstanding balance without the applicable owner decision.

### Integration

~~~text
Bill lines and exact still-available receipt evidence
   ↓
Payables scoped match proposal and consumption
   ↓
Accounting recognition and verified downstream result
~~~

### Scalability

Reconcile per-line quantities using fixed cutoff and bounded ordered pages, not bill-total-only arithmetic.

### Determinism

Use original supplier/bill/line/receipt identities, terms edition and frozen acceptance cutoff. Require a stable original operation ID across retry.

### Resource safety

Use safe Rust, exact Money and quantity arithmetic, and an authority-owned conditional consume. Unknown replies resolve original operation before a competing match.

### Errors

ReceiptAlreadyConsumed, UnitOrCurrencyMismatch and MatchAmbiguous leave unsupported portions open.

### Serialization

Carry exact accepted/matched/disputed quantities, currency-tagged amounts, receipt and bill-line IDs, evidence revision, original operation and disposition.

### Testing

**Proposed; NotRun.** At USD2 per unit, seven accepted support USD14 of a ten-unit USD20 bill, leaving USD6 disputed. Two competing proposed consumptions of the same seven units cannot both qualify. No proposed match asserts payment.
