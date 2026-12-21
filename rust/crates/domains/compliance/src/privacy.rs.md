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


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/privacy/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `breaches/mod.rs.md`, `consent/mod.rs.md`, `data_subjects/mod.rs.md`, `impact_assessments/mod.rs.md`, `privacy_compliance_assessment.rs.md`, `privacy_jurisdiction.rs.md`, `privacy_profile.rs.md`, `privacy_requirement.rs.md`, `processing/mod.rs.md`, `retention/mod.rs.md`, `rights/mod.rs.md`, `transfers/mod.rs.md`. Preserve privacy request metadata and hold evidence while keeping qualified owner execution external. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the privacy module surface contract for Compliance `privacy`. The planned target `src/privacy/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 1410.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Separate request received, identity/authority verified, approved processing and complete owner execution. Consent withdrawn persists as history; retention hold and audience checks independently gate disposition. Avoid exposing subject existence or data. No external notices or deletion in fixtures. Expose mapped local interfaces: `breaches/`, `consent/`, `data_subjects/`, `impact_assessments/`, `privacy_compliance_assessment.rs`, `privacy_jurisdiction.rs`, `privacy_profile.rs`, `privacy_requirement.rs`, `processing/`, `retention/`, `rights/`, `transfers/`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](privacy.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized privacy case and source-system receipts
   ↓
privacy module surface
   ↓
reviewed subject rights and disclosure control
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible privacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AuthorityMissing`, `RetentionHeld`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `RequestId`, `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `HoldRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../COMPLIANCE-ACCEPTANCE-162.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy request R1 has approved preparation and a retention hold but no completion receipt; retain Held status and original consent history without deleting or disclosing data.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#n`.
