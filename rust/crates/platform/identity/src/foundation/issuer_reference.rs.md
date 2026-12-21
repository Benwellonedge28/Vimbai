# Ownership

This file owns the proposed typed descriptive interface of `issuer_reference` at `src/foundation/issuer_reference.rs`, anchored to `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 350 and byte-checked against f92f21c. IssuerDescriptorRef {issuer_kind, opaque_issuer_ref, namespace_ref, edition} names a documentary issuer reference, not a trusted authority or credential.

# Does not own

This interface does not own actual identity information, evidence contents, protected data, credentials, authentication, legal determination, access decisions, operational processing, record mutation or approval. The authoritative source component, Security, Database, Documents, Accounting, Multimodal and other owners retain their respective authority.

# Invariants

- Equal issuer display labels do not merge namespaces; a reference confers no trust.
- Observations retain the exact declared source owner, scope and edition; metadata never creates operating authority.
- A proposed interface contract is not implementation, runtime or verification evidence.

# Integration

```text
invented typed reference descriptors and attributed observations
    ↓
issuer_reference proposed descriptive interface
    ↓
documentary evidence consumer
```

This is the intended abstract ownership boundary; no effect-producing calls or real payloads are provided.

# Scalability

No semantic limit is imposed on the described `issuer_reference` reference or observation collection. Actual memory, storage and scheduling remain owned by the appropriate runtime/database components, not this document.

# Determinism

For identical descriptors, scope editions and declared owner results, the documentary result is identical. Absent, Unknown, NotRun, reported negative and reported positive remain different states; names and order cannot erase referenced scope differences.

# Resource safety

Synthetic inert labels only, with no real person, contact, identifier, evidence, secret, account, configuration setting, network endpoint, live query or protected operation. The interface neither requests nor performs an effect.

# Errors

Unattributed, absent, mismatched edition or unsupported reference kind yields an unresolved descriptive result rather than a grant, identity decision or successful operation. Preserve upstream owner-reported negative result as attribution without making a new determination.

# Serialization

The proposed fields in Ownership are descriptive reference/state metadata only. Preserve kind, owner, edition and scope distinctions, including explicit missing and unknown. No credential payload, real record serialization, wire protocol or storage mechanism is defined.

# Testing

Proposed synthetic case `ID141B-10542` — NotRun: Mock I1 namespace N1 and I1 namespace N2 stay distinct descriptor references. This case evaluates the abstract typed state and ownership distinction only; no actual evidence processing or operational behavior is tested.
