> **Do not create this Rust file.** It comes from the earlier identity design. [`assurance/lifecycle/reassessment.rs`](reassessment.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed economic identity interface for `assurance_downgrade` at `src/assurance/lifecycle/assurance_downgrade.rs`. Exact master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3951, byte-verified against f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. AssuranceDowngradeObservation {prior_result_ref, later_result_ref?, claim_scope_ref, owner_reported_state}

# Does not own

This contract describes inert reference and observation shapes only. It does not own actual personal data, legal authority, credentials, authentication, permissions, real evidence collection, operational processing, financial decisions, database mutation, live queries or disclosure. Authoritative component interfaces govern their own decisions; Domain Identity does not duplicate them.

# Invariants

- Downgrade description is not actual revocation, eligibility or authorization decision; history references remain separately attributable.
- Typed reference kind, definition edition, scope and owner attribution remain distinct.
- Descriptive design and actual independent execution evidence are separate.

# Integration

```text
fictional scope-qualified owner descriptor or attributed observation
    ↓
assurance_downgrade abstract typed descriptor contract
    ↓
domain-identity design verification consumer
```

Only descriptive metadata is exchanged here; no real record or authority operation is specified.

# Scalability

No semantic limit is imposed on the number of independently scoped `assurance_downgrade` descriptions. Runtime and Database retain physical resource governance and isolation.

# Determinism

Identical reference kinds, editions, scopes and attributed observations have identical meaning. Missing, Unknown, NotRun, reported negative and reported positive states remain separate and never change simply because display labels match.

# Resource safety

Use only invented opaque labels and field-kind descriptions. No real people, private attributes, identifiers, records, credentials, network endpoints, live evidence, protected operations, database access, or external contact is involved.

# Errors

Missing owner attribution, absent observation, incompatible scope or mismatched edition must remain explicit unresolved description states, not a fabricated favorable or unfavorable determination. Preserve owner-reported result without granting or revoking any authority.

# Serialization

The illustrative typed metadata fields in Ownership preserve kind, edition, scope and owner attribution and distinguish absent from explicit Unknown. No production evidence, personal data, credential payload, actual storage or wire format is defined.

# Testing

Proposed synthetic case `ID142B-7204` — NotRun: Mock prior result A1 favorable, downgraded A2 described but owner result Unknown. Neither history nor current decision is inferred. The fixture assesses the typed descriptive distinction only; no actual identity, approval, access, financial or runtime operation is tested.
