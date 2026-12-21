# lib.rs design contract

**Contract:** TRUST9-060 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/npo/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose NPO classification and oversight, separate from ledger, identity and organization authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpoCapabilityUnqualified cannot change financing scope. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-060-A1

Read-only oversight does not reclassify restricted grant or post. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Preserve shared balance policy across NPO service entrypoints

### Ownership

This file owns consumer contract for common fund provenance across npo and npo_scale modules.

### Does not own

This file does not own executing a grant, moving cash, setting access rights or posting Ledger transactions.

### Invariants

Pinned root exposes both npo and npo_scale; documentation specifies shared fund arithmetic derived from recorded transactions and not a caller-supplied balance. Keep each response scoped to Book, fund, restriction edition and qualified programme, and expose unverified headroom rather than copying an imported or caller-supplied total.

### Integration

~~~text
Versioned Book, fund and programme references plus verified restricted observation and commitment receipts
   ↓
Preserve shared balance policy across NPO service entrypoints
   ↓
Authorized fund availability reviewer
~~~

### Scalability

Page source commitments by scoped fund cutoff without replacing them with summary counts.

### Determinism

Same exact qualified input cut must yield same amount within both supported entrypoints.

### Resource safety

No money action and no cross-programme visibility from entrypoint selection.

### Errors

ScopeMismatch or IncompleteFundCoverage when requisite proof absent; preserve known earlier source state.

### Serialization

Versioned fund ID, purpose, restriction edition, exact available/committed currency amounts and independently qualified evidence refs.

### Testing

**Proposed; NotRun.** Rev176 N02: in scoped programme A compare 100 eligible less 70 committed equals 30 via both bookkeeping views. Neither should fully qualify a competing request for 40 or reveal A's restricted availability to programme B.
