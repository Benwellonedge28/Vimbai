# Ownership

This file owns the proposed documentary boundary for source inventory scope and completeness evidence. Exact master path: `rust/xtask/docs/architecture/REPOSITORY_DISCOVERY.md`.

Source: [XTASK-DESIGN.md](../../XTASK-DESIGN.md) line 3188, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136 and 138 documentary overlays. This file is an inert design only.

# Does not own

This file does not own scanning unrelated filesystem or changing repository, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `commit_ref; path_scope_ref; discovered_refs; completion_status`; named absent states must remain distinct.
- Specific acceptance relation: if one directory unreadable in fixture, record partial discovery rather than complete.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
source inventory scope and completeness evidence source inventory
    ↓
rust/xtask/docs/architecture/REPOSITORY_DISCOVERY.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate source inventory scope and completeness evidence records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: record partial discovery rather than complete. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (one directory unreadable in fixture) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `commit_ref; path_scope_ref; discovered_refs; completion_status`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `EXT139-RUST-XTASK-DOCS-ARCHITECTURE-REPOSITORY-DISCOVERY-MD` — **NotRun (proposed synthetic example)**: one directory unreadable in fixture; expected: record partial discovery rather than complete.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.
