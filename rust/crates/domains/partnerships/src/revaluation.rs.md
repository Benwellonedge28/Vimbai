# revaluation.rs design contract

**Contract:** TRUST9-069 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Propose exact difference from eligible asset and qualified valuation editions; Accounting interprets and owner posts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerValuationBasisChanged blocks stale plan. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-069-A1

100 to 130 yields proposed 30 without ledger write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Valuation basis is not an ownership transition

### Ownership

This file owns traceable value-difference inputs for a partner change proposal.

### Does not own

This file does not own register mutation, account selection, Recognition or Ledger posting.

### Invariants

Keep legacy generated journal drafts and short references as compatibility display only. A valuation proposal references exact asset revision, observation and target agreement edition, with explicit no-change when old and new values match. Conflicting valuation revisions require a new comparison and approval linkage, not reuse of earlier approval; no valuation changes ownership by itself.

### Integration

~~~text
Asset value evidence and agreement cutoff
   ↓
Valuation basis is not an ownership transition
   ↓
Partnership transition review and Accounting
~~~

### Scalability

Page per asset with scoped revision proof and explicit unresolved lines.

### Determinism

Old and new values, valuation source, basis edition and effective date identify the proposed difference.

### Resource safety

Use exact Money and publish drafts separately from confirmed effects.

### Errors

ValuationBasisChanged, AssetLinkMismatch, TransitionUnapproved.

### Serialization

Asset and valuation revision, currency, exact delta, intended agreement edition and outcome.

### Testing

**Proposed; NotRun.** A July assessment rises USD 30 with approval still missing, then is corrected to USD 25: prior proposal stays historical and neither becomes effective ownership. Equal old and new values yield no qualified journal proposal.
