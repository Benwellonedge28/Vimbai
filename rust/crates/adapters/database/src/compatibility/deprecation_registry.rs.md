<!-- Adapters/Database deprecation registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/compatibility/deprecation_registry.rs` responsibility from the Database design. Record original consumer-visible contract, successor, parity requirements and retirement approval; no deletion by mere module presence. No implementation file exists at this planned path at the baseline. lib.rs gives BookScope a subject, Book and optional seek ID and defaults Graph atomic posting receipts to unsupported. An optional legacy seek value is not by itself a validated snapshot cursor.

# Does not own

This file does not own authorization issuance, business record meaning, retention policy, accounting decisions, financial posting integrity or provider algorithms. Use qualified input and established provider/cryptographic libraries when applicable; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Record original consumer-visible contract, successor, parity requirements and retirement approval; no deletion by mere module presence. Bind authorized scope and the applicable `StoreId, ProviderEpoch, ScopeKey, CapabilityRef, OperationId` before adapter work and when crossing a publish or resume boundary. Return evidence-qualified states, not defaults that look successful. Exact source identity remains independent of display labels and aggregate counts.

# Integration

~~~text
Admitted provider and authorized application request
   ↓
Adapters/Database deprecation registry contract
   ↓
Qualified storage result or compatibility refusal
~~~

# Scalability

No semantic limit is imposed on total scoped history. Use bounded configurable pages and resource budgets, expose explicit incomplete/continuation state when a cut cannot be fully consumed.

# Determinism

Use immutable logical IDs, effective scope, accepted epoch and stable cut. The same admitted evidence yields equivalent logical decision irrespective of provider order. Do not infer fresh authority, completion or business value from clock order or transport acknowledgments.

# Resource safety

Use safe Rust, cancellation-aware planning and bounded allocation. Stage writes or publications and revalidate required authority at the commit boundary; interruption after submit preserves original key for lookup.

# Errors

Distinguish `CapabilityUnavailable, IncompatibleContract or ScopeMismatch` and invalid input. Avoid disclosure of private IDs or values; return original-key reconciliation for unknown outcomes rather than assuming committed or aborted.

# Serialization

Version the applicable `StoreId, ProviderEpoch, ScopeKey, CapabilityRef, OperationId` with safe references, typed exact Money/quantity and original revisions. Preserve absent, explicit null and zero and do not include private payload or credentials in evidence.

# Testing

**Proposed; NotRun.** **Contract / NotRun.** Require atomic posting receipt on a provider that declares only generic Graph support; reject before mutation and keep compatibility reads available without claiming a receipt. Verify the deprecation registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.
