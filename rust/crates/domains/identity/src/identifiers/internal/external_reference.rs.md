> **Do not create this Rust file.** It comes from the earlier identity design. [`identifiers/internal/external_reference_mapping.rs`](external_reference_mapping.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed economic identity interface for `external_reference` at `src/identifiers/internal/external_reference.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3739, byte-verified against f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OpaqueExternalReferenceDescriptor {external_namespace_ref, reference_kind, fictional_label, edition}

# Does not own

This contract describes inert reference and observation shapes only. It does not own actual personal data, legal authority, credentials, authentication, permissions, real evidence collection, operational processing, financial decisions, database mutation, live queries or disclosure. Authoritative component interfaces govern their own decisions; Domain Identity does not duplicate them.

# Invariants

- External reference is not an authenticated identity, legal identifier or local association; source namespace is retained.
- Typed reference kind, definition edition, scope and owner attribution remain distinct.
- Descriptive design and actual independent execution evidence are separate.

# Integration

```text
fictional scope-qualified owner descriptor or attributed observation
    ↓
external_reference abstract typed descriptor contract
    ↓
domain-identity design verification consumer
```

Only descriptive metadata is exchanged here; no real record or authority operation is specified.

# Scalability

No semantic limit is imposed on the number of independently scoped `external_reference` descriptions. Runtime and Database retain physical resource governance and isolation.

# Determinism

Identical reference kinds, editions, scopes and attributed observations have identical meaning. Missing, Unknown, NotRun, reported negative and reported positive states remain separate and never change simply because display labels match.

# Resource safety

Use only invented opaque labels and field-kind descriptions. No real people, private attributes, identifiers, records, credentials, network endpoints, live evidence, protected operations, database access, or external contact is involved.

# Errors

Missing owner attribution, absent observation, incompatible scope or mismatched edition must remain explicit unresolved description states, not a fabricated favorable or unfavorable determination. Preserve owner-reported result without granting or revoking any authority.

# Serialization

The illustrative typed metadata fields in Ownership preserve kind, edition, scope and owner attribution and distinguish absent from explicit Unknown. No production evidence, personal data, credential payload, actual storage or wire format is defined.

# Testing

Proposed synthetic case `ID142B-7652` — NotRun: Mock NS-A/X1 and NS-B/X1 remain distinct; local association unknown. The fixture assesses the typed descriptive distinction only; no actual identity, approval, access, financial or runtime operation is tested.
