# Ownership

This file owns the proposed documentary boundary for API Server specific static route-to-security fixture coverage register. Exact master path: `rust/apps/api-server/docs/evidence/security-coverage.md`.

Source: [API-SERVER-DESIGN.md](../../API-SERVER-DESIGN.md) line 5339, SHA-256 `488386de59b6ad14d2676fd4a9c505e25fdbfbb4c9fb48b86f4296c293fdc170`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own running adversarial tests or approving protected actions, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `CoverageRow{route_ref,security_contract_ref,fixture_ref,test_target_ref,result_ref_or_absent}`; named absent states must remain distinct.
- Specific acceptance relation: if route security fixture listed but target absent, mark coverage NotRun.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
API Server specific static route-to-security fixture coverage register source inventory
    ↓
rust/apps/api-server/docs/evidence/security-coverage.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate API Server specific static route-to-security fixture coverage register records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark coverage NotRun. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (route security fixture listed but target absent) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `CoverageRow{route_ref,security_contract_ref,fixture_ref,test_target_ref,result_ref_or_absent}`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142B-RUST-APPS-API-SERVER-DOCS-EVIDENCE-SECURITY-COVERAGE-MD` — **NotRun (proposed synthetic example)**: route security fixture listed but target absent; expected: mark coverage NotRun.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
