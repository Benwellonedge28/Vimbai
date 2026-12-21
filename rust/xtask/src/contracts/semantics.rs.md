# Ownership

This file owns the proposed documentary boundary for XTASK declarative meaning comparison evidence. Exact master path: `rust/xtask/src/contracts/semantics.rs`.

Source: [CONTRACTS-DESIGN.md](../../../../contracts/CONTRACTS-DESIGN.md) line 2177, SHA-256 `8c5d9c8924e3899e7e8d8733d7cb95e97949a305b0d671105bde9fbdd2dc47f0`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own reimplementing domain semantics, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `SemanticReview{contract_ref,owner_invariant_refs,comparison_report_ref,disposition}`; named absent states must remain distinct.
- Specific acceptance relation: if same field label has distinct declared meaning in two contract revisions, record semantic incompatibility.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
XTASK declarative meaning comparison evidence source inventory
    ↓
rust/xtask/src/contracts/semantics.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK declarative meaning comparison evidence records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: record semantic incompatibility. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (same field label has distinct declared meaning in two contract revisions) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `SemanticReview{contract_ref,owner_invariant_refs,comparison_report_ref,disposition}`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142-RUST-XTASK-SRC-CONTRACTS-SEMANTICS-RS` — **NotRun (proposed synthetic example)**: same field label has distinct declared meaning in two contract revisions; expected: record semantic incompatibility.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.
