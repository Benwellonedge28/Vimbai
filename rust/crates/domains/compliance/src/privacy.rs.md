# privacy.rs design contract

**Contract:** TRUST10-030 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/privacy.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate erasure request, suppression, verified removal and replica status using authorized evidence cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PrivacyEvidenceIncomplete cannot claim full erasure. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-030-A1

Suppressed local row with unresolved replica has no global removal proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Erasure request history and active holds

### Ownership

This file owns request-state evidence, hold routing and proof of completed disposition.

### Does not own

This file does not own changing legal holds, direct deletion of owner records or privileged disclosure.

### Invariants

Legacy delete_request removes a request record, not the subject data. Qualified erasure first checks current hold and verifies each relevant owner outcome independently; recorded request, suppressed access and confirmed disposition remain separate. Retain minimal lawful evidence of request and consent revocation without allowing ordinary readers to recover suppressed data.

### Integration

~~~text
Verified request and applicable hold/owner disposition receipts
   ↓
Erasure request history and active holds
   ↓
Privacy status and authorized compliance review
~~~

### Scalability

Track required owner outcomes in bounded pages; never treat absent replica acknowledgment as erasure.

### Determinism

Bind request/version and scoped consent revision, effective authority and receipt cut.

### Resource safety

Use minimum data, current read authorization and an authorized escalation for disputed hold, not automatic deletion.

### Errors

HoldActive, EvidenceIncomplete, RequestRecordDeletedOnly.

### Serialization

Opaque subject/request references, state and applicable hold/owner receipt metadata only.

### Testing

**Proposed; NotRun.** Deleting a request record alone leaves disposition unverified. A held request stays pending and suppresses new ordinary disclosure when already revoked; clearing hold still requires owner evidence.
