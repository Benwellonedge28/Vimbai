# Ownership

This file owns the cross-subsystem attestation-to-evidence correlation model, explicitly named by the revised architecture master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 2171. Master section 58 (lines 2157–2179) assigns a distinct cross-subsystem architectural relationship role rather than an individual source-module contract. This owner-local crate architecture document references the actual authoritative source-local designs, not a second implementation. Why this separate cross-model document is necessary: the relation between evidence-reference revision, a verification result, an assurance coverage record, and the economic attestation description is not the responsibility of any individual source module; it is the independent architecture correlation.

Proposed typed correlation: Correlation tuple {economic_attestation_ref/edition, declared_claim_kind, underlying_evidence_ref/revision, verification_result_scope_ref?, assurance_coverage_ref?, owner_observation_status}. Evidence owner defines the reference; verification owner reports a scoped result; assurance owner defines coverage/limitations; attestations own the claim/attestation descriptor. The tuple correlates already described references and cannot fabricate any of them.

Existing authoritative source-local contracts (all exact paths verified in the composed preview):

- rust/crates/domains/identity/src/identity_attestations/mod.rs.md
- rust/crates/domains/identity/src/identity_attestations/assertions/mod.rs.md
- rust/crates/domains/identity/src/identity_attestations/verifiable_claims/mod.rs.md
- rust/crates/domains/identity/src/evidence/evidence.rs.md
- rust/crates/domains/identity/src/evidence/evidence_reference.rs.md
- rust/crates/domains/identity/src/verification/verification_result.rs.md
- rust/crates/domains/identity/src/assurance/assurance_result.rs.md

# Does not own

No duplicate child module, actual identity or personal records, real identifiers or evidence content, credential/biometric/proof processing, authentication, permissions, law/policy decisions, legal findings, query execution, financial effect, network exchange, external communication, data mutation or operational authorization. Existing owners remain authoritative for their own state and decisions.

# Invariants

- Evidence reference, attestation assertion, result scope and assurance coverage are independent dimensions. An attestation is not a platform authentication credential or proof of identity. Proof/provider result reference is not an assurance assessment. A reference to an earlier evidence or schema edition must not qualify a later revision.
- A correlation tuple is a documentary representation of independent owner-reported observations, not a replacement subject/evidence/decision store.
- The matching edition and scope are required for any attributed observation; absent evidence remains unknown, not a default success.
- This architecture document does not define executable procedures or certify implementation.

# Integration

```text
Evidence descriptors + scoped verification/assurance observations
    ↓
Attestation correlation description
    ↓
Scoped attestation documentation and independent evidence review
```

The producer and consumer names describe logical reference relationships, not actual data transport or protected operations.

# Scalability

No semantic limit is imposed on the number of scope-qualified correlation tuples, source editions or historical reference descriptions. The correlation model does not impose physical limits or implement independent storage. Runtime, Database and source owners retain capacity, isolation and resource responsibility.

# Determinism

Given the same synthetic reference kinds, editions, scopes and declared owner outcomes, the correlation meaning is stable. Label equality, missing evidence and reordered observations cannot convert unknown scope into verified status or erase an original historical reference. Owner-reported result label and evidence scope survive independently.

# Resource safety

Use fictional inert labels only, without real people, documents, evidence contents, credentials, actual identifiers, account material, providers, financial data, live records, network endpoints, authority actions, data mutations or external communication. Resolve reference descriptors without invoking actual identity operations.

# Errors

Missing evidence revision yields UnresolvedEvidenceReference, mismatched claim scope yields ScopeMismatch, and an unrelated assurance result is NotCovered. None is proof acceptance or issuance. These are proposed documentary qualification states, not new operational authorization decisions, error codes or evidence claims.

# Serialization

The illustrative correlation tuple in Ownership contains opaque descriptor references, explicit kind/edition/scope and independently attributed outcome labels only. Preserve missing vs Unknown vs explicit owner-reported result. This relationship model defines no data payload, credential format, persistent store, query mechanism or wire protocol. Actual representations remain defined by existing owner-local contracts.

# Testing

Proposed synthetic architecture case ID145-XMODEL-7120 — NotRun: Fictional attestation A1-v1 declares K1; evidence E1-r1 is attributed to K1; verification report V1 is Partial for K1, and assurance A2 scope K2 is unrelated. The oracle retains V1 Partial, marks K2 not covered, and leaves A1-v2 unqualified. No proof content, credential material or actual outcome is constructed. Exact owner-local link presence checked separately. This case qualifies only the documented cross-owner relationship and status distinctions; no actual identity operations, provider calls or runtime acceptance tests executed.
