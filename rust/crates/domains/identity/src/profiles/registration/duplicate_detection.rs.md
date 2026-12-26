> **Do not create this Rust file.** It comes from the earlier identity design. [`resolution/matching/candidate_generation.rs`](../../resolution/matching/candidate_generation.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed economic identity interface for `duplicate_detection` at `src/profiles/registration/duplicate_detection.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3610, byte-verified against f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. RegistrationDuplicateObservation {case_scope_ref, candidate_descriptor_refs, owner_reported_state}

# Does not own

This contract describes inert reference and observation shapes only. It does not own actual personal data, legal authority, credentials, authentication, permissions, real evidence collection, operational processing, financial decisions, database mutation, live queries or disclosure. Authoritative component interfaces govern their own decisions; Domain Identity does not duplicate them.

# Invariants

- Potential duplicate is not determined same identity; no real detection algorithm or matching personal information.
- Typed reference kind, definition edition, scope and owner attribution remain distinct.
- Descriptive design and actual independent execution evidence are separate.

# Integration

```text
fictional scope-qualified owner descriptor or attributed observation
    ↓
duplicate_detection abstract typed descriptor contract
    ↓
domain-identity design verification consumer
```

Only descriptive metadata is exchanged here; no real record or authority operation is specified.

# Scalability

No semantic limit is imposed on the number of independently scoped `duplicate_detection` descriptions. Runtime and Database retain physical resource governance and isolation.

# Determinism

Identical reference kinds, editions, scopes and attributed observations have identical meaning. Missing, Unknown, NotRun, reported negative and reported positive states remain separate and never change simply because display labels match.

# Resource safety

Use only invented opaque labels and field-kind descriptions. No real people, private attributes, identifiers, records, credentials, network endpoints, live evidence, protected operations, database access, or external contact is involved.

# Errors

Missing owner attribution, absent observation, incompatible scope or mismatched edition must remain explicit unresolved description states, not a fabricated favorable or unfavorable determination. Preserve owner-reported result without granting or revoking any authority.

# Serialization

The illustrative typed metadata fields in Ownership preserve kind, edition, scope and owner attribution and distinguish absent from explicit Unknown. No production evidence, personal data, credential payload, actual storage or wire format is defined.

# Testing

Proposed synthetic case `ID142B-8065` — NotRun: Mock fictional P1/P2 display same label, candidate review Ambiguous. Do not merge. The fixture assesses the typed descriptive distinction only; no actual identity, approval, access, financial or runtime operation is tested.
