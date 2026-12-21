# Ownership

This file owns the planned `src/security_binding/encryption/encryption_policy_binding.rs` responsibility from the [Database design](../../../DATABASE-DESIGN.md). Require current approved protection profile and matching provider capability before write or export; refuse unsupported mode rather than silently storing plaintext.

No implementation file exists at this planned path at the baseline.

Exact owning design pin: [rust/crates/adapters/database/DATABASE-DESIGN.md:2113](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/DATABASE-DESIGN.md#L2113).

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable.

# Invariants

Require current approved protection profile and matching provider capability before write or export; refuse unsupported mode rather than silently storing plaintext. Bind authorized scope and the applicable `DecisionRef, ScopeKey, OperationId, PolicyEpoch, EvidenceRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

**File-specific invariant:** Protection policy catalogue preserves declared profile and provider capability evidence independently of actual protection results.

# Integration

```text
Current approved authority and storage operation request
   ↓
Database adapter security_binding/encryption/encryption_policy_binding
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

Run [DB110-12](../../../DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-12) plus positive/negative checks on the module rule: Require current approved protection profile and matching provider capability before write or export; refuse unsupported mode rather than silently storing plaintext. Verify exact expected scope and effects. New behavior remains NotRun.

**File-specific proposed acceptance (NotRun):** Two synthetic provider descriptors claim same profile P; one has missing capability evidence. Keep unqualified outcome and do not process records or choose a fallback.

Original acceptance trace: `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#db110-12`. This is design qualification only; execution and owner acceptance remain NotRun.
