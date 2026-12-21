# Ownership

This file owns the planned `src/privacy_binding/data_classification_reference.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Persist approved classification reference with owning authority and version; unknown classification takes the conservative allowable path.

No implementation file exists at this planned path at the baseline.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 2179; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Persist approved classification reference with owning authority and version; unknown classification takes the conservative allowable path. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Store only supplied classification-reference identity, edition and status; database does not define classification policy.

# Integration

```text
Authoritative disposition and hold evidence
   ↓
Database adapter privacy_binding/data_classification_reference
   ↓
Qualified policy-bound receipt or blocker
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `LegalHold, IncompleteCoverage or UnapprovedDisclosure` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Classification reference C1 edition 2 names document D7; candidate edition 3 is pending, so stored edition 2 remains historical evidence.

Run [DB110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10) plus positive/negative checks on the module rule: Persist approved classification reference with owning authority and version; unknown classification takes the conservative allowable path. Verify exact expected scope and effects. New behavior remains NotRun.
