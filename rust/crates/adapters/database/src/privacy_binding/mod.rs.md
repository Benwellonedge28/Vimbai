# Ownership

This file owns the planned `src/privacy_binding/mod.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Consume approved privacy decisions and verify scoped dispositions without making legal determinations or authorization decisions.

No implementation file exists at this planned path at the baseline.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:2178](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L2178).

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Consume approved privacy decisions and verify scoped dispositions without making legal determinations or authorization decisions. Bind authorized scope and the applicable `ScopeKey, GenerationId, PolicyDecisionRef, HoldRevision, Disposition` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

**File-specific invariant:** Expose exactly these owner-local direct contracts: data_classification_reference.rs, field_visibility_binding.rs, disclosure_scope.rs, data_minimisation_binding.rs, sensitive_field_binding.rs, retention_policy_binding.rs, legal_hold_binding.rs, authorised_erasure_binding.rs, anonymisation_binding.rs, diagnostic_redaction.rs, privacy_verification.rs; closure is a declared interface relation, not an access grant, operation trigger, provider qualification or proof of owner effect. Direct owner-local child contracts: `anonymisation_binding.rs.md`, `authorised_erasure_binding.rs.md`, `data_classification_reference.rs.md`, `data_minimisation_binding.rs.md`, `diagnostic_redaction.rs.md`, `disclosure_scope.rs.md`, `field_visibility_binding.rs.md`, `legal_hold_binding.rs.md`, `privacy_verification.rs.md`, `retention_policy_binding.rs.md`, `sensitive_field_binding.rs.md`.

# Integration

```text
Authoritative disposition and hold evidence
   ↓
Database adapter privacy_binding/mod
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

Run [DB110-10](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10) plus positive/negative checks on the module rule: Consume approved privacy decisions and verify scoped dispositions without making legal determinations or authorization decisions. Verify exact expected scope and effects. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** An inert interface catalogue for src/privacy_binding declares all 11 direct contracts except privacy_verification.rs. Mark incomplete until the missing descriptor is present; closure does not execute any operation.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-10`. This is design qualification only; execution and owner acceptance remain NotRun.
