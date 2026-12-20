# figures.rs design contract

**Contract:** TRUST9-066 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/figures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compute exact scoped partner shares under admitted ratios and common currency; reconcile residues explicitly.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerValuationMissing blocks unqualified aggregate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-066-A1

Three allocable units shared equally yield three total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Keep capital arithmetic separate from contributed cash

### Ownership

This file owns read-only exact capital-sum compatibility and independent payment-status provenance.

### Does not own

This file does not own partner rights, classification decisions, account transfers, payout or Ledger posting.

### Invariants

Pinned total_capital folds partner_contribution over supplied rows using Common Money; a missing contribution is accepted as compatibility zero. Show confirmed amounts only when record identity, scope and source receipt qualify; avoid casting a commitment, a partner loan, or a legacy missing field as independently received capital.

### Integration

~~~text
Scoped partner rows, contribution receipts and exact basis owner evidence
   ↓
Keep capital arithmetic separate from contributed cash
   ↓
Authorized capital summary reviewer
~~~

### Scalability

Use incremental bounded sums with source row completeness; no silent truncation.

### Determinism

Preserve row identity and exact denomination; valuation cut and confirmed receipt status are separate.

### Resource safety

Allow only scoped rows and avoid showing amounts from unrelated partners or Books.

### Errors

MissingQualifiedReceipt does not change legacy result or imply actual payment.

### Serialization

Versioned PartnerId, ContributionRef, exact Money, source cut and planned/confirmed classification.

### Testing

**Proposed; NotRun.** Original profile GCX08: a computed departing-partner amount is not cash settlement. Rev176 P02: report USD100 committed, USD60 verified and USD40 outstanding; a separate USD20 loan and legacy absent zero must not change verified capital.
