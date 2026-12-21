# Ownership

This file owns the planned `src/integration/security/evidence_binding.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Return safe source, decision and verified effect references distinctly; audit evidence does not perform authority grant.

No implementation file exists at this planned path at the baseline.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:2638](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L2638).

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Return safe source, decision and verified effect references distinctly; audit evidence does not perform authority grant. Bind authorized scope and the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

**File-specific invariant:** An integration evidence readback distinguishes source reference, authority-result reference and effect receipt; an audit observation cannot create a permit or owner effect.

# Integration

```text
Owning platform component and verified storage context
   ↓
Database adapter integration/security/evidence_binding
   ↓
Qualified scoped component result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnavailableBoundary, ScopeMismatch or StaleAuthority` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `ComponentId, ScopeKey, OperationId, PolicyEpoch, EffectReceiptRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

Run [DB110-07](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-07) plus positive/negative checks on the module rule: Return safe source, decision and verified effect references distinctly; audit evidence does not perform authority grant. Verify exact expected scope and effects. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** Three fabricated references identify one source, a recorded decision, and no effect receipt. Preserve the first two and effect unknown; no underlying records accessed.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-07`. This is design qualification only; execution and owner acceptance remain NotRun.
