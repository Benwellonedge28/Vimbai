# Ownership

This file owns the proposed typed economic identity interface for `evidence_mapping` at `src/import/evidence_mapping.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1815, byte-verified against f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. ImportedEvidenceMappingDescription {source_evidence_kind_ref, source_edition, target_evidence_kind_ref, attribution_ref?, reported_status}

# Does not own

This contract describes inert reference and observation shapes only. It does not own actual personal data, legal authority, credentials, authentication, permissions, real evidence collection, operational processing, financial decisions, database mutation, live queries or disclosure. Authoritative component interfaces govern their own decisions; Domain Identity does not duplicate them.

# Invariants

- Mapping does not establish evidence validity or completeness. Original evidence reference and provenance remain separately attributable.
- Typed reference kind, definition edition, scope and owner attribution remain distinct.
- Descriptive design and actual independent execution evidence are separate.

# Integration

```text
fictional scope-qualified owner descriptor or attributed observation
    ↓
evidence_mapping abstract typed descriptor contract
    ↓
domain-identity design verification consumer
```

Only descriptive metadata is exchanged here; no real record or authority operation is specified.

# Scalability

No semantic limit is imposed on the number of independently scoped `evidence_mapping` descriptions. Runtime and Database retain physical resource governance and isolation.

# Determinism

Identical reference kinds, editions, scopes and attributed observations have identical meaning. Missing, Unknown, NotRun, reported negative and reported positive states remain separate and never change simply because display labels match.

# Resource safety

Use only invented opaque labels and field-kind descriptions. No real people, private attributes, identifiers, records, credentials, network endpoints, live evidence, protected operations, database access, or external contact is involved.

# Errors

Missing owner attribution, absent observation, incompatible scope or mismatched edition must remain explicit unresolved description states, not a fabricated favorable or unfavorable determination. Preserve owner-reported result without granting or revoking any authority.

# Serialization

The illustrative typed metadata fields in Ownership preserve kind, edition, scope and owner attribution and distinguish absent from explicit Unknown. No production evidence, personal data, credential payload, actual storage or wire format is defined.

# Testing

Proposed synthetic case `ID142B-7725` — NotRun: Mock E1 source edition v1 and target descriptor v2. Target evidence validity NotRun. The fixture assesses the typed descriptive distinction only; no actual identity, approval, access, financial or runtime operation is tested.
