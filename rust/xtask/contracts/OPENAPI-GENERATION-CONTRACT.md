# Ownership

This file owns the proposed documentary boundary for XTASK OpenAPI artifact source lineage and generation report contract. Exact master path: `rust/xtask/contracts/OPENAPI-GENERATION-CONTRACT.md`.

Source: [XTASK-DESIGN.md](../XTASK-DESIGN.md) line 3105, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own generating active files or publishing OpenAPI, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `specification_ref; route_inventory_revision; schema_inventory_revision; artifact_digest_ref; report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if artifact digest cites source route revision from prior commit, mark stale output.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
XTASK OpenAPI artifact source lineage and generation report contract source inventory
    ↓
rust/xtask/contracts/OPENAPI-GENERATION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK OpenAPI artifact source lineage and generation report contract records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark stale output. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (artifact digest cites source route revision from prior commit) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `specification_ref; route_inventory_revision; schema_inventory_revision; artifact_digest_ref; report_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-OPENAPI-GENERATION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: artifact digest cites source route revision from prior commit; expected: mark stale output.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
