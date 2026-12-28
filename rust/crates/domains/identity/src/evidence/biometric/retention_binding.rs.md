# Ownership

This file owns the proposed descriptive domain identity interface at src/evidence/biometric/retention_binding.rs, exact revised master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 581; master bytes verified f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OpaqueRetentionRequirementReference {evidence_category_ref, owner_policy_edition, scope_ref, owner_observation_state}

# Does not own

No actual identity information, biometric content or measurement, recognition/matching, liveness method, credential, verification procedure, real evidence handling, permission decision, legal authority, notification, privacy processing, mutation or runtime operation. External owner components remain authoritative; Domain Identity owns descriptor meaning only.

# Invariants

- Reference describes a privacy/retention requirement only, without biometric storage, collection, deletion or processing workflow. Actual lawful retention and disposal remain owner responsibilities.
- Owner-attributed outcomes remain scoped to their exact reference, edition and claim context; unknown evidence cannot become successful verification.
- This is documentary design, not an implementation or execution claim.

# Integration

```text
fictional owner-attributed scope and reference label
    ↓
retention_binding descriptive domain interface
    ↓
design evidence reviewer
```

No actual provider call or real content is processed.

# Scalability

No semantic limit is imposed on the number of scope-qualified reference or observation descriptions. Runtime/Database retains physical resource governance; a documentary interface does not consume actual evidence resources.

# Determinism

Identical synthetic descriptors, kinds, editions, scopes and attributed statuses have the same documentary meaning. Missing, Unknown, NotRun and owner-reported outcomes remain distinct; no conclusion is inferred by equal display label.

# Resource safety

Use only inert invented labels; no real person, biometric data/template/measurement, personal record, credential, actual assessment, private content, live network, collection, access or operation is supplied. No storage, disclosure, processing or deletion occurs.

# Errors

Absent source attribution, mismatched scope or edition, missing observation or unsupported descriptor kind remains explicit unresolved state. A reported negative owner outcome stays scoped and attributed rather than a new determination.

# Serialization

Proposed illustrative fields in Ownership carry reference labels and declared status only, preserving absent versus Unknown and scope/edition. No real biometric/evidence data, credentials, wire or persistence structure is defined.

# Testing

Proposed synthetic case ID145-7536 — NotRun: Mock category E1 references retention descriptor R1, current disposition NotRun; E2 references R2 scope unrelated. Neither is retained/deleted by a description. Any child-path closure is a separate documentary check, not executed implementation or evidence handling.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `57d0709cf9759f4754eb48859a0fb51c5a833a708b70f0f7bc58fd5d1fa4940f`.
Exact canonical source companion: `rust/crates/domains/identity/src/evidence/biometric/retention_binding.rs.md` (revised master line 581).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 581,2753,2779, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/biometric_evidence/deletion_binding.rs (1277). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Preserve requested disposal and authoritative owner result independently of retention requirement. Proposed BiometricDisposalReferenceObservation {opaque_category_ref, original_request_ref, retention_policy_ref, scope_ref, legal_hold_ref?, owner_decision_ref?, owner_completion_ref?, owner_reported_state}. A request/retention period cannot establish disposal; lawful retention/disposal action belongs solely to applicable privacy/storage owner. No embedded biometric or other original content.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input opaque scoped request/owner observations, applicable policy revision and optional hold reference. Output documentary outcome correlation or unresolved; no execution, storage deletion or guarantee. Independent current retention and historical reference rules remain respected. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
evidence/biometric/retention_binding preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input opaque scoped request/owner observations, applicable policy revision and optional hold reference. Output documentary outcome correlation or unresolved; no execution, storage deletion or guarantee. Independent current retention and historical reference rules remain respected. The external authority remains responsible for its own result and any real effect.

### Scalability

No semantic limit is imposed on the number of legitimate scoped reference records by this proposal; bound resource use and work by explicit policy, preserve completeness and cancellation status.

### Determinism

Pin typed record identities, owner evidence revisions, requirement edition and subject/purpose scope; compare identical reference inputs and source snapshots deterministically. Do not infer a result from unavailable external observations.

### Resource safety

Future Safe Rust implementation, bounded reference validation and cleanup; no raw biometric/credential material, protected contents, live data access, external calls or actual state changes in this documentary proposal.

### Errors

Distinguish missing owner result, incompatible scope/revision, ambiguous mapping, unknown required semantics and incomplete work. Preserve original identity and history and return explicit unresolved observation, not success or authorization.

### Serialization

Version only the proposed typed opaque reference record. Retain original owner, scope, identity, edition, attributed result and explicit unknown status; no personal payload, private evidence content, executable instructions or inferred authority.

### Testing

**Proposed; NotRun.** ID146-BIO-02: synthetic E1 has requested disposal with separately reported hold conflict; do not represent erased. E2 has owner decision but no completion reference; completion stays unknown. No actual erasure or retention determination. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
