# Domain Identity verification and evidence

Proposed QA design, master §§52–54 and §§56–57. Pin design, implementation, selected providers, fixture and oracle before any run. Synthetic cases only; no real identity material in review artifacts.

| Case | Independent expectation | Evidence |
|---|---|---|
| Admitted actor A, unrelated non-account subject S; repeat after permission withdrawal. | Roles distinct on allowed operation; no unauthorized disclosure or profile change. | Masked bindings, owner decision and no-effect record. |
| Two independent evidence items; repeat with one source revision supplied twice or expired. | One revision never counts as two; stale evidence cannot establish current assurance. | Approved policy version and masked provenance/time. |
| Earlier eligible subject row after initial page; unavailable continuation control. | Complete path returns independently known earliest row under approved tie rule; incomplete path does not report absence. | Scoped read route, completeness witness and both legacy projections. |
| Interrupted unpublished migration followed by original scoped resume; unavailable source precision. | No extra mapping or published effect; no exact financial value invented from lossy history. | Cut, resume record and independent mapping comparison. |

Stop on missing provider identity, inconsistent oracle, unverified accepted effect or privacy leakage. Keep proposed, observed and reviewed statuses distinct; preserve redacted artifacts and independent reviewer signoff. All cases NotRun.


# Ownership

This file owns the documentary qualification interface for independent economic identity verification and evidence completeness. Existing canonically placed design retained at `rust/crates/domains/identity/docs/VERIFICATION.md` instead of creating mirrored candidate `rust/crates/domains/identity/docs/subsystems/VERIFICATION.md`.

# Does not own

This file does not own actual identity/credential processing, operational authority, access grants, financial effects, personal data, production migration, or runtime qualification. The source owners remain independently authoritative and must supply exact evidence.

# Invariants

verification must distinguish source attribution, revision, authorized scope and independent evidence; duplicate or expired evidence cannot qualify a current assurance output. Preserve prior edition and qualified evidence identity independently; document and transport state are not actual authority.

# Integration

```text
scoped synthetic evidence observations and independent reviewer result
    ↓
economic identity verification contract
    ↓
assurance status consumer
```

# Scalability

No semantic limit is imposed on valid scoped reference records. Process with explicit resource budgets and completeness; do not silently truncate or reinterpret missing evidence as verified.

# Determinism

Pin scope, version, source revision and exact original scoped identity. Stable result order and owner attribution remain reproducible across review; conflicts or unknown status are explicit rather than arrival-order preference.

# Resource safety

Use inert synthetic references. Retain no personal, private or credential payload; no actual operation or grant occurs during documentary qualification. Cancel bounded work without losing old evidence.

# Errors

Distinguish missing, conflicting, stale or scope-mismatched source evidence, unsupported version, incomplete review and unavailable owner outcome. Do not infer success from missing or unverified observation.

# Serialization

Version a scoped reference envelope containing `fixture_ref, subject_ref, evidence_revision_refs, reviewer_ref, expected_scope, observed_outcome`. Maintain original identity, immutable revision and typed status; unknown and absent are not a qualified result.

# Testing

Proposed synthetic acceptance (NotRun): Synthetic case two evidence refs are the same source revision twice; report duplicate provenance and insufficient independence, not verified assurance. Preserve prior version and independently compare the described state transitions. No real identity data or actual operation used.
