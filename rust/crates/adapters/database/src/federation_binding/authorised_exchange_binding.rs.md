# Ownership

This file owns the planned `src/federation_binding/authorised_exchange_binding.rs` responsibility from the [Database design](../../DATABASE-DESIGN.md). Require current permission for named origin, destination, scope and selected artifacts; prior export does not establish subsequent permission.

No implementation file exists at this planned path at the baseline.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:2555](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L2555).

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Require current permission for named origin, destination, scope and selected artifacts; prior export does not establish subsequent permission. Bind authorized scope and the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

**File-specific invariant:** An exchange evidence summary keeps declared origin/destination reference and external permission edition separately from independently confirmed transfer.

# Integration

```text
Approved external scope, origin and exchange request
   ↓
Database adapter federation_binding/authorised_exchange_binding
   ↓
Isolated remote reference or reconciliation result
```

Unsupported semantically important capability must be refused or use a separately approved equivalent path; preserve legacy routes until parity is verified.

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `UnknownLineage, ScopeMismatch or ExchangeNotPermitted` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `PeerId, OriginCut, ScopeKey, ArtifactRef, ExchangeDecisionRef` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

Run [DB110-05](../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-05) plus positive/negative checks on the module rule: Require current permission for named origin, destination, scope and selected artifacts; prior export does not establish subsequent permission. Verify exact expected scope and effects. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** A fabricated exchange entry has selected references but missing current permission. Preserve unresolved status and no transfer or source payload details.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-05`. This is design qualification only; execution and owner acceptance remain NotRun.
