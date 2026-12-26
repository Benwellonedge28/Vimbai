> **Do not create this Rust file.** It comes from the earlier identity design. [`evidence/inconsistencies/conflicting_attributes.rs`](../../evidence/inconsistencies/conflicting_attributes.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed descriptive interface of `document_consistency` at `src/documents/processing/document_consistency.rs`, anchored to `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3848 and byte-checked against f92f21c. DocumentConsistencyObservation {document_edition_ref, compared_scope_ref, source_evidence_refs, owner_reported_state} describes evidence scope only, never contents.

# Does not own

This interface does not own actual identity information, evidence contents, protected data, credentials, authentication, legal determination, access decisions, operational processing, record mutation or approval. The authoritative source component, Security, Database, Documents, Accounting, Multimodal and other owners retain their respective authority.

# Invariants

- Consistency is distinct from authenticity and no conclusion follows from matching labels.
- Observations retain the exact declared source owner, scope and edition; metadata never creates operating authority.
- A proposed interface contract is not implementation, runtime or verification evidence.

# Integration

```text
invented typed reference descriptors and attributed observations
    ↓
document_consistency proposed descriptive interface
    ↓
documentary evidence consumer
```

This is the intended abstract ownership boundary; no effect-producing calls or real payloads are provided.

# Scalability

No semantic limit is imposed on the described `document_consistency` reference or observation collection. Actual memory, storage and scheduling remain owned by the appropriate runtime/database components, not this document.

# Determinism

For identical descriptors, scope editions and declared owner results, the documentary result is identical. Absent, Unknown, NotRun, reported negative and reported positive remain different states; names and order cannot erase referenced scope differences.

# Resource safety

Synthetic inert labels only, with no real person, contact, identifier, evidence, secret, account, configuration setting, network endpoint, live query or protected operation. The interface neither requests nor performs an effect.

# Errors

Unattributed, absent, mismatched edition or unsupported reference kind yields an unresolved descriptive result rather than a grant, identity decision or successful operation. Preserve upstream owner-reported negative result as attribution without making a new determination.

# Serialization

The proposed fields in Ownership are descriptive reference/state metadata only. Preserve kind, owner, edition and scope distinctions, including explicit missing and unknown. No credential payload, real record serialization, wire protocol or storage mechanism is defined.

# Testing

Proposed synthetic case `ID141B-7500` — NotRun: Mock document D1-v1 and D1-v2 have equal display labels but consistency result Unknown. No authenticity finding is produced. This case evaluates the abstract typed state and ownership distinction only; no actual evidence processing or operational behavior is tested.
