# Ownership

This file owns the proposed documentary boundary for decision revision and supersession evidence. Exact master path: `gateway/go/docs/evidence/architectural-decisions.md`.

Source: [GO-GATEWAY-DESIGN.md](../../GO-GATEWAY-DESIGN.md) line 3798, SHA-256 `636cc6d57dc1b1aff74bd9293688f89ffa74f42f20d554379ada48e73f5bd3d9`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136 and 138 documentary overlays. This file is an inert design only.

# Does not own

This file does not own approving architectural decisions, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `decision_ref; decision_revision; supersession_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if two decisions conflict at same revision, retain unresolved conflict.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
decision revision and supersession evidence source inventory
    ↓
gateway/go/docs/evidence/architectural-decisions.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate decision revision and supersession evidence records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain unresolved conflict. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (two decisions conflict at same revision) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `decision_ref; decision_revision; supersession_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `EXT139-GATEWAY-GO-DOCS-EVIDENCE-ARCHITECTURAL-DECISIONS-MD` — **NotRun (proposed synthetic example)**: two decisions conflict at same revision; expected: retain unresolved conflict.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.
