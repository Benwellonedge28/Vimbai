# lib.rs design contract

**Contract:** TRUST8-047 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose assets registry and lifecycle evidence, not physical custody, maintenance or direct posting authority.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetCapabilityNotQualified cannot claim applied effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-047-A1

Viewing active assets cannot issue a depreciation posting or checkout. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Assets facade: independent retirement and derecognition

### Ownership

This file owns the public asset lifecycle read boundary and explicit compatibility states.

### Does not own

This file does not own proceeds confirmation, Accounting treatment, journal execution or physical custody.

### Invariants

Retirement, consideration, derecognition and durable posting are separate claims. An approved quote is never settlement.

### Integration

~~~text
asset lifecycle records and evidence
   ↓
asset lifecycle read boundary
   ↓
scoped asset and Accounting readers
~~~

### Scalability

Page by asset and edition; partial owner coverage cannot establish completeness.

### Determinism

Freeze asset, lifecycle edition and receipt cutoff; corrections refer to a new edition.

### Resource safety

Reject mismatched asset and Book references before joining evidence.

### Errors

EvidenceUnavailable differs from AssetScopeMismatch.

### Serialization

Expose asset/lifecycle revision, exact quoted amount tagged Quote, and independent settlement and derecognition state.

### Testing

Proposed; NotRun. Physically retired asset with USD 300 quote and no Accounting decision or receipts reads retired, settlement and derecognition unconfirmed.

Provenance: pinned owner source, line 29; original design case `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#A03`.
