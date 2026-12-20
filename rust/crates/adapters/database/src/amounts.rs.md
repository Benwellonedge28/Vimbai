# amounts.rs design contract

**Contract:** TRUST6-002 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/amounts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Map canonical Common Money and currency metadata without performing business arithmetic or float conversion.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MoneyEncodingUnqualified cannot write adjusted value. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-002-A1

Signed exact amount and currency retain authorized value through write/read. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified amount codec and distinct missing/null/zero

### Ownership

This file owns adapter representation of exact Common Money and amount-presence states.

### Does not own

This file does not own currency policies, rounding decisions, or recognition.

### Invariants

Legacy amount helpers accept numeric compatibility input and amount_or_zero conflates missing/null. Protected interfaces use versioned exact decimal encoding and retain explicit missing/null distinctions. Parse canonical text directly; if existing fixed wire scale cannot represent the value without rounding, refuse or negotiate a new approved encoding edition. Never silently adjust quantities.

### Integration

~~~text
Common exact amount and versioned schema
   ↓
Qualified amount codec and distinct missing/null/zero
   ↓
Scoped persistence and interoperability clients
~~~

### Scalability

Stream bounded records and reject unsupported individual precision without silently rounding a whole batch.

### Determinism

Fix codec version, representation and currency/scale before hashing or comparing decoded records.

### Resource safety

Use checked precision with exact Money; legacy convenience conversion is not qualified replay.

### Errors

PrecisionUnsupported, RequiredAmountMissing, NullNotAllowed.

### Serialization

Typed presence discriminant, exact decimal string and currency/codec revision.

### Testing

**Proposed; NotRun.** Round-trip 123456789012345678901.550001 plus distinct missing/null/zero; unsupported precision returns an error without preserving a changed number.
