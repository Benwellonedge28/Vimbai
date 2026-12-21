# Ownership

This file owns the proposed documentary boundary for Local Runtime Security authority report citation contract. Exact master path: `rust/apps/local-runtime/contracts/SECURITY-BINDING-CONTRACT.md`.

Source: [LOCAL-RUNTIME-DESIGN.md](../LOCAL-RUNTIME-DESIGN.md) line 2490, SHA-256 `25ac62c3c7fa48866133e0dc57823de419055e70a602a5b58b566e064489339b`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own making permission decisions or accessing secrets, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `host_ref; subject_ref; policy_revision; decision_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if host report ready but no Security decision report, keep authority unverified.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Local Runtime Security authority report citation contract source inventory
    ↓
rust/apps/local-runtime/contracts/SECURITY-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Local Runtime Security authority report citation contract records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: keep authority unverified. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (host report ready but no Security decision report) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `host_ref; subject_ref; policy_revision; decision_report_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-SECURITY-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: host report ready but no Security decision report; expected: keep authority unverified.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
