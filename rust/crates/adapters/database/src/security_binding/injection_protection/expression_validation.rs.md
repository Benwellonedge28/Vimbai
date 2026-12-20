<!-- Database expression validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/security_binding/injection_protection/expression_validation.rs` responsibility from the Database design. Accept only typed supported query tree nodes under schema, scope and configured work limits; refuse invalid or unknown operators. No implementation file exists at this planned path at the baseline.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Accept only typed supported query tree nodes under schema, scope and configured work limits; refuse invalid or unknown operators. Bind authorized scope and the applicable `DecisionRef, ScopeKey, OperationId, PolicyEpoch, EvidenceRef` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Current approved authority and storage operation request
   ↓
Database expression validation
   ↓
Authorized provider boundary or safe denial
~~~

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

**Proposed; NotRun.** **Security / NotRun.** An earlier export approval does not allow a widened audience/filter. Changed scope is denied before creating output. Approved protected storage fails closed if required protection or current authority cannot be verified. Separately verify this expression validation read model reports unavailable rather than making an unqualified owner result appear complete.
