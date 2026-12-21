# equity_changes.rs design contract

**Contract:** TRUST8-069 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/equity_changes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project classified exact owner receipts and valuation context from one cut, distinguishing equity movement, funding proposal and outstanding approval.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EquityMovementCutIncomplete prevents qualified changes statement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-069-A1

Exclude one authorized reserve transfer: report shows incomplete despite current balances. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Equity statements distinguish declaration and posting

### Ownership

This file owns qualified presentation of statement events at period cut.

### Does not own

This file does not own approving declarations, moving funds or minting receipts.

### Invariants

Legacy statement aggregates transaction types. Qualified dividends use separate approved declaration, posted ledger and confirmed settlement application states. Later proof informs a new edition, never overwrites issued report.

### Integration

~~~text
Declaration and independent owner receipts
   ↓
Equity statements distinguish declaration and posting
   ↓
Equity report review
~~~

### Scalability

Page complete period coverage.

### Determinism

Pin company, declaration edition and receipt cutoff.

### Resource safety

No dispatch and protect private recipient details.

### Errors

PostingUnknown, SettlementUnverified, CoverageIncomplete.

### Serialization

Declaration/entity IDs and independent exact receipt categories.

### Testing

**Proposed; NotRun.** USD100 declared no posting receipt shows declared only; later evidence changes a successor, not original bytes.
