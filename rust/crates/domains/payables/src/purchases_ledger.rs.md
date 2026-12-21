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


## Candidate 120: future owner-local module boundary (design-only; NotRun)

The live flat source `src/purchases_ledger.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/payables/PAYABLES-DESIGN.md` line 560; direct owner-local child documentation verified: purchases_context.rs, creditor_transaction_reference.rs, movement_classification.rs, transaction_history.rs, accounts/mod.rs, movements/mod.rs, control/mod.rs, projections/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

The purchase-obligation reader exposes source bill identity, recorded balance status and independently linked settlement evidence as distinct metadata. A matching display amount alone is not evidence of obligation discharge.

Proposed acceptance (NotRun): Two synthetic bills B1 and B2 with equal amounts but distinct bill IDs; a receipt links only to B2. Reading B1 preserves unresolved settlement status and neither view writes any ledger state.

Named existing case: `rust/crates/domains/payables/PAYABLES-ACCEPTANCE-159.md#a` (NotRun).

### Ownership

This file owns the purchases ledger module surface contract for Payables `purchases_ledger`. The planned target `src/purchases_ledger/mod.rs` appears in the [pinned master](../PAYABLES-DESIGN.md) at source line 560.

### Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

### Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Expose declared child interfaces: `accounts/`, `control/`, `creditor_transaction_reference.rs`, `movement_classification.rs`, `movements/`, `projections/`, `purchases_context.rs`, `transaction_history.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](purchases_ledger.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified supplier, obligation and original document evidence
   ↓
purchases ledger module surface
   ↓
scoped open payables and controls
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible purchases ledger module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A](../PAYABLES-ACCEPTANCE-159.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
