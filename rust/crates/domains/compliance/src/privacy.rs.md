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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/compliance/src/privacy.rs` to the master-planned future façade `rust/crates/domains/compliance/src/privacy/mod.rs` (master `rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:1410`). The current flat module remains the single active implementation. Current source SHA-256: `f6603e66ac7edcc7fe5ccc83e0ddfa083fb8f2b54b4f8b9a5dc6d4ecdf0aec1c`, predecessor design SHA-256: `198f1dee667212373b5df695a8b5138ec846c53c71a590e1b9ce084f03ff3830`. The current owner contract describes: Separate erasure request, suppression, verified removal and replica status using authorized evidence cut.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `privacy.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `REQUEST` (L32), `CONSENT` (L34), `KINDS` (L37), `open_request` (L47), `privacy_requests` (L74), `amend_request` (L89), `delete_request` (L109), `record_consent` (L120), `revoke_consent` (L144), `consents_for` (L160), `privacy_dashboard` (L176), `overdue_requests` (L203).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
privacy flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`privacy_profile.rs.md`](privacy/privacy_profile.rs.md) (SHA-256 `f9fb694f003b9e16820bb17f7cbfdf7ea8d5ad65fd194ffef345d1ebad64b2cc`).
- [`privacy_requirement.rs.md`](privacy/privacy_requirement.rs.md) (SHA-256 `475c098425c8b43bbbe2819f31d3b070b48ebd47420f364bc68efa0a095c9821`).
- [`privacy_jurisdiction.rs.md`](privacy/privacy_jurisdiction.rs.md) (SHA-256 `27e1459fa95cefccf7569e61c65580a7fb73f44a2bcc9b9712887c0a8044bf1b`).
- [`privacy_compliance_assessment.rs.md`](privacy/privacy_compliance_assessment.rs.md) (SHA-256 `face92176cb6e239d12061fb2fe504c5acfc715679ec164042c692a784de824e`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4979 (NotRun).** Compare the pinned `REQUEST` declaration at source line 32 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_request_starts_pending_and_is_settled_by_amendment`, `a_consent_is_withdrawn_rather_than_deleted` No source migration, build, or runtime acceptance was performed.
