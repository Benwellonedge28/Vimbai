> **Do not create this Rust file.** It comes from the earlier identity design. [`lifecycle/transitions/entity_dissolution_evidence.rs`](../../lifecycle/transitions/entity_dissolution_evidence.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed economic identity interface for `dissolution` at `src/subjects/legal_entity/dissolution.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3570, byte-verified against f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. EntityDissolutionDescription {entity_descriptor_ref, prior_record_edition, owner_evidence_ref?, reported_status}

# Does not own

This contract describes inert reference and observation shapes only. It does not own actual personal data, legal authority, credentials, authentication, permissions, real evidence collection, operational processing, financial decisions, database mutation, live queries or disclosure. Authoritative component interfaces govern their own decisions; Domain Identity does not duplicate them.

# Invariants

- Historical references endure after described dissolution; dissolution metadata is not an independent legal determination or history deletion.
- Typed reference kind, definition edition, scope and owner attribution remain distinct.
- Descriptive design and actual independent execution evidence are separate.

# Integration

```text
fictional scope-qualified owner descriptor or attributed observation
    ↓
dissolution abstract typed descriptor contract
    ↓
domain-identity design verification consumer
```

Only descriptive metadata is exchanged here; no real record or authority operation is specified.

# Scalability

No semantic limit is imposed on the number of independently scoped `dissolution` descriptions. Runtime and Database retain physical resource governance and isolation.

# Determinism

Identical reference kinds, editions, scopes and attributed observations have identical meaning. Missing, Unknown, NotRun, reported negative and reported positive states remain separate and never change simply because display labels match.

# Resource safety

Use only invented opaque labels and field-kind descriptions. No real people, private attributes, identifiers, records, credentials, network endpoints, live evidence, protected operations, database access, or external contact is involved.

# Errors

Missing owner attribution, absent observation, incompatible scope or mismatched edition must remain explicit unresolved description states, not a fabricated favorable or unfavorable determination. Preserve owner-reported result without granting or revoking any authority.

# Serialization

The illustrative typed metadata fields in Ownership preserve kind, edition, scope and owner attribution and distinguish absent from explicit Unknown. No production evidence, personal data, credential payload, actual storage or wire format is defined.

# Testing

Proposed synthetic case `ID142B-8216` — NotRun: Mock fictional entity E1 dissolution reported, prior financial ref F1 retains E1; no record is erased. The fixture assesses the typed descriptive distinction only; no actual identity, approval, access, financial or runtime operation is tested.
