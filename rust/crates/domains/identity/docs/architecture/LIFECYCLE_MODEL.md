# Ownership

This file owns the cross-subsystem lifecycle observation, history, offline reconciliation and event attribution, explicitly named by the revised architecture master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 2175. Master section 58 (lines 2157–2179) assigns a distinct cross-subsystem architectural relationship role rather than an individual source-module contract. This owner-local crate architecture document references the actual authoritative source-local designs, not a second implementation. Why this separate cross-model document is necessary: historical reference continuity spans separate lifecycle, offline, event and migration owners. Their correlation cannot be adequately captured in a single transition or event module.

Proposed typed correlation: Correlation tuple {record_ref, prior/expected/observed edition, proposed lifecycle state, owner outcome ref?, reassessment scope/status, offline reconciliation status, emitted-event descriptor/publication state, historical reference refs}. Profile/lifecycle owners define record semantics; Runtime/Database own actual execution; Offline Sync owns replication; Events owns event transport; Migration owns historical compatibility descriptors.

Existing authoritative source-local contracts (all exact paths verified in the composed preview):

- rust/crates/domains/identity/src/lifecycle/transitions/mod.rs.md
- rust/crates/domains/identity/src/lifecycle/revisions/mod.rs.md
- rust/crates/domains/identity/src/lifecycle/reassessment/mod.rs.md
- rust/crates/domains/identity/src/lifecycle/reconciliation/mod.rs.md
- rust/crates/domains/identity/src/profiles/management/profile_revision.rs.md
- rust/crates/domains/identity/src/offline/mod.rs.md
- rust/crates/domains/identity/src/events/mod.rs.md
- rust/crates/domains/identity/src/migration/mod.rs.md

# Does not own

No duplicate child module, actual identity or personal records, real identifiers or evidence content, credential/biometric/proof processing, authentication, permissions, law/policy decisions, legal findings, query execution, financial effect, network exchange, external communication, data mutation or operational authorization. Existing owners remain authoritative for their own state and decisions.

# Invariants

- Requested change, owner-reported result, recorded/observed edition, offline transport acknowledgement, reassessment result and event publication are independent facts. Do not rewrite history or assume remote authority consulted. Archived/expired/revoked description never deletes historical financial attribution or creates permission.
- A correlation tuple is a documentary representation of independent owner-reported observations, not a replacement subject/evidence/decision store.
- The matching edition and scope are required for any attributed observation; absent evidence remains unknown, not a default success.
- This architecture document does not define executable procedures or certify implementation.

# Integration

```text
Lifecycle and profile revision observations + offline/reassessment evidence labels
    ↓
Historical lifecycle correlation description
    ↓
Migration, event publication evidence and financial-reference review
```

The producer and consumer names describe logical reference relationships, not actual data transport or protected operations.

# Scalability

No semantic limit is imposed on the number of scope-qualified correlation tuples, source editions or historical reference descriptions. The correlation model does not impose physical limits or implement independent storage. Runtime, Database and source owners retain capacity, isolation and resource responsibility.

# Determinism

Given the same synthetic reference kinds, editions, scopes and declared owner outcomes, the correlation meaning is stable. Label equality, missing evidence and reordered observations cannot convert unknown scope into verified status or erase an original historical reference. Owner-reported result label and evidence scope survive independently.

# Resource safety

Use fictional inert labels only, without real people, documents, evidence contents, credentials, actual identifiers, account material, providers, financial data, live records, network endpoints, authority actions, data mutations or external communication. Resolve reference descriptors without invoking actual identity operations.

# Errors

Edition mismatch, unreported durable result, unavailable remote observation and missing publication outcome stay separate unresolved evidence states; transport receipt is not record commitment. These are proposed documentary qualification states, not new operational authorization decisions, error codes or evidence claims.

# Serialization

The illustrative correlation tuple in Ownership contains opaque descriptor references, explicit kind/edition/scope and independently attributed outcome labels only. Preserve missing vs Unknown vs explicit owner-reported result. This relationship model defines no data payload, credential format, persistent store, query mechanism or wire protocol. Actual representations remain defined by existing owner-local contracts.

# Testing

Proposed synthetic architecture case ID145-XMODEL-7127 — NotRun: Mock P1 expected r1, observed local r2, remote status Unknown, reassessment Pending, publication NotRun and owner result Unknown. Historical journal description J1 still names r1. Oracle treats change result Unknown, preserves J1→r1, and leaves current-assessment and publication status unqualified. No actual synchronization, mutation or replay. Exact owner-local link presence checked separately. This case qualifies only the documented cross-owner relationship and status distinctions; no actual identity operations, provider calls or runtime acceptance tests executed.
