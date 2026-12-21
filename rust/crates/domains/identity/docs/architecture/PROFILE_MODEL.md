# Ownership

This file owns the cross-subsystem economic profile, subject, operational account, Book and financial reference model, explicitly named by the revised architecture master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 2163. Master section 58 (lines 2157–2179) assigns a distinct cross-subsystem architectural relationship role rather than an individual source-module contract. This owner-local crate architecture document references the actual authoritative source-local designs, not a second implementation. Why this separate cross-model document is necessary: profile model is a cross-owner relationship between operational actor, economic participant, Book context and financial meaning, which is not owned by the profile record file alone.

Proposed typed correlation: Correlation tuple {economic_subject_ref/kind, economic_profile_ref/revision, operational_account_descriptor?, subject/account association status, book_ref?, financial_participant_ref?, claim coverage/status refs}. Subject owns economic participant kind; Profile owns scoped record/history; Platform Identity owns account/actor; Books owns Book records/lifecycle; Accounting owns financial facts and participant-use references; verification own scoped claim result.

Existing authoritative source-local contracts (all exact paths verified in the composed preview):

- rust/crates/domains/identity/src/subjects/subject.rs.md
- rust/crates/domains/identity/src/subjects/mod.rs.md
- rust/crates/domains/identity/src/profiles/profile.rs.md
- rust/crates/domains/identity/src/profiles/mod.rs.md
- rust/crates/domains/identity/src/integration/platform_identity/mod.rs.md
- rust/crates/domains/identity/src/integration/books/mod.rs.md
- rust/crates/domains/identity/src/integration/accounting/mod.rs.md
- rust/crates/domains/identity/src/attributes/attribute_definition.rs.md
- rust/crates/domains/identity/src/verification/verification_result.rs.md

# Does not own

No duplicate child module, actual identity or personal records, real identifiers or evidence content, credential/biometric/proof processing, authentication, permissions, law/policy decisions, legal findings, query execution, financial effect, network exchange, external communication, data mutation or operational authorization. Existing owners remain authoritative for their own state and decisions.

# Invariants

- Economic subject, profile, operational account, Book and financial participant are distinct kinds even when labels match. An association description cannot create an account, transfer a Book, give ownership, establish membership, authorize operations or imply that a financial transaction occurred. Historical Book/Accounting references must retain their original profile edition.
- A correlation tuple is a documentary representation of independent owner-reported observations, not a replacement subject/evidence/decision store.
- The matching edition and scope are required for any attributed observation; absent evidence remains unknown, not a default success.
- This architecture document does not define executable procedures or certify implementation.

# Integration

```text
Economic subject/profile descriptors plus account, Book and Accounting references
    ↓
Cross-domain profile reference and scope correlation
    ↓
Book and Accounting reference-integrity review
```

The producer and consumer names describe logical reference relationships, not actual data transport or protected operations.

# Scalability

No semantic limit is imposed on the number of scope-qualified correlation tuples, source editions or historical reference descriptions. The correlation model does not impose physical limits or implement independent storage. Runtime, Database and source owners retain capacity, isolation and resource responsibility.

# Determinism

Given the same synthetic reference kinds, editions, scopes and declared owner outcomes, the correlation meaning is stable. Label equality, missing evidence and reordered observations cannot convert unknown scope into verified status or erase an original historical reference. Owner-reported result label and evidence scope survive independently.

# Resource safety

Use fictional inert labels only, without real people, documents, evidence contents, credentials, actual identifiers, account material, providers, financial data, live records, network endpoints, authority actions, data mutations or external communication. Resolve reference descriptors without invoking actual identity operations.

# Errors

Unattributed association or mismatched profile edition stays UnresolvedAssociation; absent Book membership, financial fact and verification result simply remain unknown, not negative or positive decision. These are proposed documentary qualification states, not new operational authorization decisions, error codes or evidence claims.

# Serialization

The illustrative correlation tuple in Ownership contains opaque descriptor references, explicit kind/edition/scope and independently attributed outcome labels only. Preserve missing vs Unknown vs explicit owner-reported result. This relationship model defines no data payload, credential format, persistent store, query mechanism or wire protocol. Actual representations remain defined by existing owner-local contracts.

# Testing

Proposed synthetic architecture case ID145-XMODEL-7130 — NotRun: Fictional subject E1 and operational account E1 same label but separate kinds. Profile P1-r1 referenced by Book B1 and journal ref J1; P1-r2 is described with verification NotRun and association Unknown. Oracle retains J1→P1-r1, does not conclude Book access or financial commitment, and does not derive legal identity from account label. Exact owner-local link presence checked separately. This case qualifies only the documented cross-owner relationship and status distinctions; no actual identity operations, provider calls or runtime acceptance tests executed.
