<!-- Privacy / sovereignty constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns the sovereignty constraints contract for Reference Data `privacy`. The planned target `src/privacy/sovereignty_constraints.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2041.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected or external action runs here.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. For sovereignty constraints, link the privacy record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Only an edition qualified for the requested owner, scope and cutoff can be used; an alias, staged package or display label cannot replace it.

# Integration

~~~text
sanitized dataset event and verified audience policy
   ↓
Privacy / sovereignty constraints
   ↓
authorized observers and synthetic validation
~~~

# Scalability

No semantic limit is imposed on eligible sovereignty constraints work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for sovereignty constraints, link the privacy record to its original source edition, scope and cutoff. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
