# Ownership

This file owns the proposed documentary boundary for local runtime host instance identification metadata. Exact master path: `rust/apps/local-runtime/contracts/INSTANCE-CONTRACT.md`.

Source: [LOCAL-RUNTIME-DESIGN.md](../LOCAL-RUNTIME-DESIGN.md) line 2484, SHA-256 `8b8ca316a0e69d0e0cd60172f75f6c85ca6b29f6b7a776ff8b3b68cd35955d15`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own allocating runtime instances or managing local services, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `host_instance_ref; installation_ref; deployment_ref; lifecycle_report_revision`; named absent states must remain distinct.
- Specific acceptance relation: if restarted host instance ID differs from prior instance while display name stable, retain distinct instances.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
local runtime host instance identification metadata source inventory
    ↓
rust/apps/local-runtime/contracts/INSTANCE-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate local runtime host instance identification metadata records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain distinct instances. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (restarted host instance ID differs from prior instance while display name stable) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `host_instance_ref; installation_ref; deployment_ref; lifecycle_report_revision`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-INSTANCE-CONTRACT-MD` — **NotRun (proposed synthetic example)**: restarted host instance ID differs from prior instance while display name stable; expected: retain distinct instances.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
