# Ownership

This file owns the proposed documentary boundary for Go host certificate rotation status synthetic fixture. Exact master path: `gateway/go/tests/fault_injection/certificate_rotation_failure_test.go`.

Source: [GO-GATEWAY-DESIGN.md](../../GO-GATEWAY-DESIGN.md) line 3288, SHA-256 `636cc6d57dc1b1aff74bd9293688f89ffa74f42f20d554379ada48e73f5bd3d9`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own rotating keys or handling actual credentials, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `rotation_request_ref; fixture_key_version_ref; rotation_report_ref_or_absent; prior_profile_ref`; named absent states must remain distinct.
- Specific acceptance relation: if failed rotation report points prior profile, retain rotation failure and unresolved active-certificate evidence separately.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Go host certificate rotation status synthetic fixture source inventory
    ↓
gateway/go/tests/fault_injection/certificate_rotation_failure_test.go documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Go host certificate rotation status synthetic fixture records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain rotation failure and unresolved active-certificate evidence separately. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (failed rotation report points prior profile) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `rotation_request_ref; fixture_key_version_ref; rotation_report_ref_or_absent; prior_profile_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142B-GATEWAY-GO-TESTS-FAULT-INJECTION-CERTIFICATE-ROTATION-FAILURE-TEST-GO` — **NotRun (proposed synthetic example)**: failed rotation report points prior profile; expected: retain rotation failure and unresolved active-certificate evidence separately.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
