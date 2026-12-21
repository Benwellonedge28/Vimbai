# Ownership

This file owns the cross-subsystem attribute definition, profile revision and evidence correlation, explicitly named by the revised architecture master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 2164. Master section 58 (lines 2157–2179) assigns a distinct cross-subsystem architectural relationship role rather than an individual source-module contract. This owner-local crate architecture document references the actual authoritative source-local designs, not a second implementation. Why this separate cross-model document is necessary: schema definition, value-kind metadata, profile history and evidence provenance are individually owned, while linking their revisions consistently is a distinct architecture-wide invariant.

Proposed typed correlation: Correlation tuple {profile_ref/revision, attribute_definition_ref/edition, opaque value-kind state, provenance_ref/revision?, evidence_ref/revision?, scoped_verification_result_ref?}. Attribute owner defines schema/kind/definition edition; Profile owns association/history; Evidence owns attribution; Verification owns result scope. No actual personal attribute value is represented.

Existing authoritative source-local contracts (all exact paths verified in the composed preview):

- rust/crates/domains/identity/src/attributes/attribute_definition.rs.md
- rust/crates/domains/identity/src/attributes/attribute.rs.md
- rust/crates/domains/identity/src/attributes/attribute_value.rs.md
- rust/crates/domains/identity/src/attributes/attribute_provenance.rs.md
- rust/crates/domains/identity/src/profiles/profile.rs.md
- rust/crates/domains/identity/src/profiles/management/profile_revision.rs.md
- rust/crates/domains/identity/src/evidence/evidence_reference.rs.md
- rust/crates/domains/identity/src/verification/verification_result.rs.md

# Does not own

No duplicate child module, actual identity or personal records, real identifiers or evidence content, credential/biometric/proof processing, authentication, permissions, law/policy decisions, legal findings, query execution, financial effect, network exchange, external communication, data mutation or operational authorization. Existing owners remain authoritative for their own state and decisions.

# Invariants

- Absent, ExplicitNull, DeclaredKind and InvalidDescription remain different. Attribute-definition edition and profile revision are separate; evidence reference of one edition cannot qualify a changed definition or profile. One verified attribute claim does not establish whole-profile identity.
- A correlation tuple is a documentary representation of independent owner-reported observations, not a replacement subject/evidence/decision store.
- The matching edition and scope are required for any attributed observation; absent evidence remains unknown, not a default success.
- This architecture document does not define executable procedures or certify implementation.

# Integration

```text
Attribute schema and provenance descriptors + profile revision description
    ↓
Attribute/profile/evidence correlation
    ↓
Scoped identity evidence and profile-history review
```

The producer and consumer names describe logical reference relationships, not actual data transport or protected operations.

# Scalability

No semantic limit is imposed on the number of scope-qualified correlation tuples, source editions or historical reference descriptions. The correlation model does not impose physical limits or implement independent storage. Runtime, Database and source owners retain capacity, isolation and resource responsibility.

# Determinism

Given the same synthetic reference kinds, editions, scopes and declared owner outcomes, the correlation meaning is stable. Label equality, missing evidence and reordered observations cannot convert unknown scope into verified status or erase an original historical reference. Owner-reported result label and evidence scope survive independently.

# Resource safety

Use fictional inert labels only, without real people, documents, evidence contents, credentials, actual identifiers, account material, providers, financial data, live records, network endpoints, authority actions, data mutations or external communication. Resolve reference descriptors without invoking actual identity operations.

# Errors

Unknown attribute-definition edition or unmatched profile/evidence revision leads to unresolved correlation, not default value or verified profile. These are proposed documentary qualification states, not new operational authorization decisions, error codes or evidence claims.

# Serialization

The illustrative correlation tuple in Ownership contains opaque descriptor references, explicit kind/edition/scope and independently attributed outcome labels only. Preserve missing vs Unknown vs explicit owner-reported result. This relationship model defines no data payload, credential format, persistent store, query mechanism or wire protocol. Actual representations remain defined by existing owner-local contracts.

# Testing

Proposed synthetic architecture case ID145-XMODEL-7121 — NotRun: Synthetic profile P1-r1 references attribute definition D1-v1 with kind Absent and evidence E1 not present; P1-r2 references D1-v2 with ExplicitNull. A verification result scoped D1-v1 cannot describe D1-v2, and neither Absent nor ExplicitNull becomes numerical-zero kind. Expect original history preserved and v2 evaluation Unknown. Exact owner-local link presence checked separately. This case qualifies only the documented cross-owner relationship and status distinctions; no actual identity operations, provider calls or runtime acceptance tests executed.
