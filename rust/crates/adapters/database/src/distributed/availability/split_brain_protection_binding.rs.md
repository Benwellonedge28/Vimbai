<!-- Database split brain protection binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/distributed/availability/split_brain_protection_binding.rs` responsibility from the Database design. Refuse protected mutation when writer authority is ambiguous or a stale fencing token remains; no deadline-based assumption of unique writer. No implementation file exists at this planned path at the baseline.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Refuse protected mutation when writer authority is ambiguous or a stale fencing token remains; no deadline-based assumption of unique writer. Bind authorized scope and the applicable `StoreId, PartitionId, AuthorityEpoch, FenceToken, ReadCut` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Current topology and authorized fencing decision
   ↓
Database split brain protection binding
   ↓
Qualified route or refused mutation
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `StaleWriter, RouteConflict or IncomparableCut` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, PartitionId, AuthorityEpoch, FenceToken, ReadCut` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** **Distributed / NotRun.** Writer A loses its lease during a partition and writer B is promoted. Reject A at the commit boundary even if it still accepts connections. If fencing cannot be proved, refuse protected writes. Separately verify this split brain protection binding read model reports unavailable rather than making an unqualified owner result appear complete.
