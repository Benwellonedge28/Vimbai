# Ownership

This file owns the proposed documentary boundary for XTASK static contract inventory source provenance. Exact master path: `rust/xtask/contracts/contract_discovery.rs`.

Source: [XTASK-DESIGN.md](../XTASK-DESIGN.md) line 1491, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own executing live contract consumers, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `contract_ref; source_path_ref; revision; discovery_status`; named absent states must remain distinct.
- Specific acceptance relation: if one unreadable directory in fixture omitted, retain discovery incomplete.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
XTASK static contract inventory source provenance source inventory
    ↓
rust/xtask/contracts/contract_discovery.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK static contract inventory source provenance records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain discovery incomplete. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (one unreadable directory in fixture omitted) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `contract_ref; source_path_ref; revision; discovery_status`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-CONTRACT-DISCOVERY-RS` — **NotRun (proposed synthetic example)**: one unreadable directory in fixture omitted; expected: retain discovery incomplete.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.
