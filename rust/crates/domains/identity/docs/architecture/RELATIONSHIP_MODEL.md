# Ownership

This file owns the cross-subsystem economic relationship and representation reference boundaries, explicitly named by the revised architecture master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 2170. Master section 58 (lines 2157–2179) assigns a distinct cross-subsystem architectural relationship role rather than an individual source-module contract. This owner-local crate architecture document references the actual authoritative source-local designs, not a second implementation. Why this separate cross-model document is necessary: representation relationship evidence must correlate across economic subject metadata, organisational membership, ownership and Security without any one owner duplicating another or supplying effective authority.

Proposed typed correlation: Correlation tuple {relationship_ref/revision, role_kind, left/right economic subject descriptor refs, relation scope, evidence refs?, represented-subject reference?, Ownership/Tenancy reported observation refs?, Security reported decision ref?}. Relationship owner defines economic relationship metadata; Ownership owns ownership/control records; Tenancy owns membership; Security owns authority/permissions; Resolution owns scoped association observation.

Existing authoritative source-local contracts (all exact paths verified in the composed preview):

- rust/crates/domains/identity/src/subjects/mod.rs.md
- rust/crates/domains/identity/src/relationships/mod.rs.md
- rust/crates/domains/identity/src/relationships/relationship.rs.md
- rust/crates/domains/identity/src/relationships/representation/mod.rs.md
- rust/crates/domains/identity/src/relationships/organisational/mod.rs.md
- rust/crates/domains/identity/src/integration/tenancy/mod.rs.md
- rust/crates/domains/identity/src/integration/ownership/mod.rs.md
- rust/crates/domains/identity/src/integration/security/mod.rs.md
- rust/crates/domains/identity/src/resolution/linking/mod.rs.md

# Does not own

No duplicate child module, actual identity or personal records, real identifiers or evidence content, credential/biometric/proof processing, authentication, permissions, law/policy decisions, legal findings, query execution, financial effect, network exchange, external communication, data mutation or operational authorization. Existing owners remain authoritative for their own state and decisions.

# Invariants

- A relationship kind is not a legal, ownership, membership or authorization verdict. Representation claim, independent relationship evidence, ownership result, membership status and protective authorization outcome remain separate scopes. A linking proposal or same displayed party label cannot establish actual representation or merge two subjects.
- A correlation tuple is a documentary representation of independent owner-reported observations, not a replacement subject/evidence/decision store.
- The matching edition and scope are required for any attributed observation; absent evidence remains unknown, not a default success.
- This architecture document does not define executable procedures or certify implementation.

# Integration

```text
Subject and relationship descriptor metadata plus independent owner-status refs
    ↓
Relationship/representation cross-owner correlation
    ↓
Economic-relationship and authority-boundary design review
```

The producer and consumer names describe logical reference relationships, not actual data transport or protected operations.

# Scalability

No semantic limit is imposed on the number of scope-qualified correlation tuples, source editions or historical reference descriptions. The correlation model does not impose physical limits or implement independent storage. Runtime, Database and source owners retain capacity, isolation and resource responsibility.

# Determinism

Given the same synthetic reference kinds, editions, scopes and declared owner outcomes, the correlation meaning is stable. Label equality, missing evidence and reordered observations cannot convert unknown scope into verified status or erase an original historical reference. Owner-reported result label and evidence scope survive independently.

# Resource safety

Use fictional inert labels only, without real people, documents, evidence contents, credentials, actual identifiers, account material, providers, financial data, live records, network endpoints, authority actions, data mutations or external communication. Resolve reference descriptors without invoking actual identity operations.

# Errors

Relation scope mismatch, missing represented-party reference or unattributed owner decision is unresolved descriptive metadata; not operative approval, refusal, legal authority or a new claim. These are proposed documentary qualification states, not new operational authorization decisions, error codes or evidence claims.

# Serialization

The illustrative correlation tuple in Ownership contains opaque descriptor references, explicit kind/edition/scope and independently attributed outcome labels only. Preserve missing vs Unknown vs explicit owner-reported result. This relationship model defines no data payload, credential format, persistent store, query mechanism or wire protocol. Actual representations remain defined by existing owner-local contracts.

# Testing

Proposed synthetic architecture case ID145-XMODEL-7131 — NotRun: Mock organisation O1 represents relation R1 type representative, economic subject S1; membership descriptor M1 scope O2 is unrelated, Ownership result Unknown and Security owner decision NotRun. Oracle preserves R1 claimed scope O1/S1, rejects reuse of M1/O2 as evidence, and permits no cross-scope authority or inferred membership; no actual relationship action. Exact owner-local link presence checked separately. This case qualifies only the documented cross-owner relationship and status distinctions; no actual identity operations, provider calls or runtime acceptance tests executed.
