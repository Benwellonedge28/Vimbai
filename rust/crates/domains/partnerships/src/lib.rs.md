# lib.rs design contract

**Contract:** TRUST9-068 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose agreement views and proposal services, no tenancy assignment or financial effect authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipCapabilityUnknown withholds effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-068-A1

Partner ratio forecast cannot alter membership or post. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Separate shared figures, savings-group observations and posting proof

### Ownership

This file owns consumer contract for root exports and noncustodial figure provenance across partnership modules.

### Does not own

This file does not own cash custody, authorizing or executing distributions, NPO logic, Book grants or ledger posting.

### Invariants

Pinned root exposes agreement, changes, dissolution, figures, groups and revaluation; shared arithmetic lives in figures while group observations are Book-scoped. Keep shared totals distinct from real received funds, and keep drafted journal evidence separate from actual Ledger commitment.

### Integration

~~~text
Synthetic Book-scoped group contribution records, independent receipt provenance and any disclosed schedule
   ↓
Separate shared figures, savings-group observations and posting proof
   ↓
Authorized partnerships or savings-group report reviewer
~~~

### Scalability

Use bounded scoped contribution pages and expose uncovered positions rather than silently coercing them.

### Determinism

Pin contribution records and original scope; parameter order doesn't change register quantities or receipt state.

### Resource safety

No independent movement of money and no inferred Book access from group participation.

### Errors

MissingReceiptEvidence or ScopeMismatch leaves confirmed total and unresolved amounts separate.

### Serialization

Versioned group/partner references, exact measured contribution totals and separate payment/ledger status.

### Testing

**Proposed; NotRun.** Rev176 P06: three USD20 pledges and two verified observations produce confirmed40 and outstanding20. Shared figures and a proposed schedule for60 do not imply authority, confirmation or payout.
