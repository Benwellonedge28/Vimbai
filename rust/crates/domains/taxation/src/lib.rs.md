# lib.rs design contract

**Contract:** TRUST8-118 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Require explicit configured jurisdiction and policy and delegate exact computations. Refrain from claiming monetary posting authority.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxJurisdictionUnsupported refuses different-default profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-118-A1

Absent jurisdiction deliberately returns no rate or effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Tax facade: transport acknowledgment and accepted filing

### Ownership

This file owns the public compatibility boundary for tax compliance status.

### Does not own

This file does not own authority acceptance, remittance or Ledger posting.

### Invariants

Validation, acknowledgement, accepted filing, paid and posted are distinct facts. Schema validity and transport ACK do not imply acceptance.

### Integration

~~~text
tax return revision and submission evidence
   ↓
compliance facade
   ↓
scoped compliance readers
~~~

### Scalability

Read receipts in stable pages by original submission; preserve incomplete coverage.

### Determinism

Freeze Book, taxpayer, jurisdiction, filing revision and evidence cutoff.

### Resource safety

Deny out-of-scope joins and keep read paths inert.

### Errors

ReceiptScopeMismatch differs from AcceptanceNotConfirmed.

### Serialization

Retain filing edition and separate references for validation, acknowledgement, acceptance, payment and posting.

### Testing

Proposed; NotRun. USD 10 validated return plus transport ACK remains acknowledged, neither accepted, paid nor posted.

Provenance: pinned owner source, line 17; original design case `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#E`.
