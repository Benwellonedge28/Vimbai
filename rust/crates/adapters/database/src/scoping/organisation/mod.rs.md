# Ownership

This file owns the planned `src/scoping/organisation/mod.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Bind organization and Book relationship at effective authority cut while partition placement remains independent.

No implementation file exists at this planned path at the baseline.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 1100 for `rust/crates/adapters/database/src/scoping/organisation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Bind organization and Book relationship at effective authority cut while partition placement remains independent. Bind authorized scope and the applicable `DecisionRef, ScopeKey, OperationId, PolicyEpoch, EvidenceRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

Reconciliation rule: Expose exactly the direct owner interfaces organisation_scope.rs, organisation_book_binding.rs, organisation_record_binding.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `organisation_book_binding.rs.md`, `organisation_record_binding.rs.md`, `organisation_scope.rs.md`.

# Integration

```text
Current approved authority and storage operation request
   ↓
Database adapter scoping/organisation/mod
   ↓
Authorized provider boundary or safe denial
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `StaleAuthority, ScopedDenial or CapabilityConflict` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `DecisionRef, ScopeKey, OperationId, PolicyEpoch, EvidenceRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/scoping/organisation against its 3 declared direct children; omitting organisation_record_binding.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [db110-12](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-12).

Run [DB110-12](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-12) plus positive/negative checks on the module rule: Bind organization and Book relationship at effective authority cut while partition placement remains independent. Verify exact expected scope and effects. New behavior remains NotRun.
