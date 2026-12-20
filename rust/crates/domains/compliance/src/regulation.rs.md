# regulation.rs design contract

**Contract:** TRUST10-031 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/regulation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve approved jurisdiction, edition, interval and applicability independently of display locale.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RegulatoryApplicabilityUnresolved withholds affirmative status. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-031-A1

Two overlapping unresolved editions refuse selection. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Distinguish legacy dashboard display from qualified coverage

### Ownership

This file owns read-only bookkeeping of configured regulatory-record coverage, separate from independent compliance conclusions.

### Does not own

This file does not own defining or enforcing law, regulator submissions, obligations, penalties or accounting effects.

### Invariants

Pinned compliance_dashboard requires company_id and returns 100.0 for no stored regulations. Keep that legacy display in its original version; a qualified reporting view distinguishes unavailable evidence from an independently verified empty population and receipt from actual regulator acceptance. Neither zero row count nor transport acknowledgement proves compliance.

### Integration

~~~text
BookScope, CompanyId and scoped evidence coverage cut
   ↓
Distinguish legacy dashboard display from qualified coverage
   ↓
Authorized compliance dashboard adapter
~~~

### Scalability

Page qualified company rows by stable scope; display missing-source coverage separately.

### Determinism

Keep exact configuration edition and receipt provenance; legacy percent and qualified coverage are independent.

### Resource safety

Before row retrieval check current authorized Book scope and avoid foreign report counts.

### Errors

NoSourceCoverage or AcceptanceUnconfirmed never promoted to pass.

### Serialization

Versioned company, report scope, legacy display metric and explicit coverage/acceptance evidence.

### Testing

**Proposed; NotRun.** Original profile TFX04 has local rendering success without submission receipt: report remains draft or approved locally. Rev176 R contrasts legacy empty 100 with missing coverage, then substitutes transport-only acknowledgement; both qualified conclusions remain unresolved.
