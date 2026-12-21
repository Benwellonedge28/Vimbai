# banking_http.rs design contract

**Contract:** TRUST10-007 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/banking_http.rs). Pinned source sampled (730ecfbd5316f00a4ca9834573fef2e4cbedcc3d). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Exercise qualified non-custodial observation and original receipt lookup.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankingOutcomeUnknown must not fabricate settled transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-007-A1

Timeout then original observation resolve yields zero transfers. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reconciliation listing has explicit state filters, not journal attestations

### Ownership

This file owns Own the scripted local listing characterization for a completed record and an in-progress record.

### Does not own

This file does not own bank adjustments, matching execution, grant changes, account flows or posting.

### Invariants

The existing in_progress filter returns rec-2 rather than rec-1. Qualification of the administrative completed state is distinct from any journal reference; listing a state does not manufacture a posting effect.

### Integration

~~~text
Scripted two-record bank reconciliation list and explicit status filter
   ↓
Reconciliation listing has explicit state filters, not journal attestations
   ↓
Reconciliation list/dashboard readers
~~~

### Scalability

Use one fixed page containing both outcome states so filtering cannot silently disappear

### Determinism

Freeze fixture IDs/statuses; separately assert completed and in_progress selectors without generating financial owners

### Resource safety

Use stub responses only, no external provider or real accounts

### Errors

Unknown status and empty result are different fixtures; do not coerce absence into a completed reconciliation

### Serialization

Preserve legacy array and state string names, keep any richer posting-provenance API version separate

### Testing

**Proposed; NotRun.** Run proposed isolated list reads per status with a completed row and null journal field; assert correct exclusion and no invented journal identity. NotRun.
