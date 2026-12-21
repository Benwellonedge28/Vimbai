# Ownership

This file owns the proposed documentary boundary for XTASK source inventory scope and completion status contract. Exact master path: `rust/xtask/contracts/REPOSITORY-DISCOVERY-CONTRACT.md`.

Source: [XTASK-DESIGN.md](../XTASK-DESIGN.md) line 3088, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own scanning other files or mutating repository, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `root_ref; commit_ref; discovered_path_refs; incomplete_scope_refs`; named absent states must remain distinct.
- Specific acceptance relation: if one directory inaccessible while report says complete, mark discovery incomplete.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
XTASK source inventory scope and completion status contract source inventory
    ↓
rust/xtask/contracts/REPOSITORY-DISCOVERY-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK source inventory scope and completion status contract records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark discovery incomplete. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (one directory inaccessible while report says complete) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `root_ref; commit_ref; discovered_path_refs; incomplete_scope_refs`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-REPOSITORY-DISCOVERY-CONTRACT-MD` — **NotRun (proposed synthetic example)**: one directory inaccessible while report says complete; expected: mark discovery incomplete.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
