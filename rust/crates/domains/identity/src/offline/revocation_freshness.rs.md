# Ownership

This file owns the proposed synthetic design contract of revocation_freshness at canonical path src/offline/revocation_freshness.rs. Exact revised master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1336, pinned bytes checked f92f21c. RevocationFreshnessObservation {attestation_ref, last_owner_report_edition, current_availability_state, reported_freshness_label}

# Does not own

No actual identity, personal data, credential, operating authority, legal determination, record mutation, evidence processing, store operation, actual matching/verification, permission decision or external communication. Authoritative components retain actual operation ownership. Proposed benchmark timing and runtime tests are unrun evidence.

# Invariants

- Unavailable remote revocation check cannot establish not revoked or currently valid; no credential processing.
- Synthetic fixture source-labelled scopes, editions, explicit absent/Unknown and attributed status remain distinct.
- Documentary coverage is never runtime success or actual authority.

# Integration

```text
fictional scoped descriptor/evidence fixture
    ↓
revocation_freshness descriptive interface and proposed acceptance case
    ↓
design verification consumer
```

No real operation is represented.

# Scalability

No semantic limit is imposed on the number of reference-description cases. The proposed fixture counts are test workload examples, not business ceilings. Future benchmark harness must declare memory, CPU/time budgets and dataset size, and report exhaustion or incomplete scope rather than truncate into a pass.

# Determinism

The same synthetic descriptor labels, kinds, claim scopes and owner-reported outcomes produce the same declared oracle. A changed scope or missing observation remains distinct; no timing or implementation result is fabricated.

# Resource safety

Use finite invented descriptor fixtures only. No real personal record, evidence content, credential, actual identifier, protected operation, identity search, network endpoints or live database. Record NotRun when no authorized execution evidence exists.

# Errors

Incomplete fixture scope, absent owner attribution, edition mismatch, unresolved or Unknown outcome are separately recorded. A failed or unrun case is not converted into success; resource exhaustion must be surfaced.

# Serialization

Illustrative typed fixture fields in Ownership describe metadata references and scoped outcome labels only. Preserve explicit Unknown separate from absent and owner-reported negative outcomes; no actual data payload, credential, storage or wire format.

# Testing

Proposed synthetic case ID144B-7964 — NotRun: Mock A1 older revocation report, network external unavailable, current revocation freshness Unknown. Expected result is the declared fixture oracle, not a measured or operational result. All performance and acceptance execution remain NotRun.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/distributed/revocation_propagation_binding.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4556`).

Attach issuer namespace, revocation scope/edition, and independent propagation observation reference to the freshness description. Attestation lifecycle remains authoritative for issuer revocation state; Offline Sync reports observed propagation and Security retains admission decisions. Neither a replica acknowledgment nor fresh transport status establishes current validity.

Fixture A146-R03: synthetic issuer declaration v7 withdraws A3; replica reports receiving v6 only. Expected: issuer withdrawal remains attributed, replica freshness stale, current assurance not inferred. **NotRun**; documentary oracle, not runtime evidence.

**Legacy capability:** `rust/crates/domains/identity/src/federation/reconciliation/revocation_binding.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4336`).

Distinguish a reported withdrawal of an accepted assertion from its current freshness observation. Bind exact assertion, issuer authority, accepted scope, owner edition and separately observed current status. Historic exchange provenance remains attributed and is not erased by the freshness description.

Fixture A146-R06: accepted assertion F6 scope Q has an issuer-reported withdrawal at edition 9; current remote status unavailable. Expected: withdrawal history remains attributable, current scope status unresolved, no substitution. **NotRun**; documentary oracle, not runtime evidence.
