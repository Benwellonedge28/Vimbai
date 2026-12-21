# read.rs design contract

**Contract:** TRUST6-018 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/read.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Return exact-cut authorized view and distinguish absent row from corrupt/unavailable data.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseReadIncomplete forbids false empty success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-018-A1

Required row unreadable within otherwise valid scan; result incomplete and no qualified pagination claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Read source evidence

### Ownership

This file owns scoped contract and observable outcome at fn refused.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

A protected read distinguishes malformed, absent, withheld, explicit null and zero; default only when registered semantics allow it. Pinned source observation: Compatibility helpers support defaults and optional parsing.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Read source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

### Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence. Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

### Testing

**Proposed; NotRun.** SR06 (NotRun): Migrate identical total but missing record, changed precision or unknown schema Expected: Block activation until scoped ID and exact-value coverage agrees.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
