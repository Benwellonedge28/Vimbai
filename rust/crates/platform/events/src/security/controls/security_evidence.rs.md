<!-- Security Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the security evidence contract for Events `security/controls`. The pinned owner design declares `src/security/controls/security_evidence.rs` at line 1868.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Validate security evidence against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Integration

~~~text
current scope and approved declarative filters
   ↓
Security Evidence
   ↓
authorized projection and access review
~~~

# Scalability

No semantic limit is imposed on eligible security evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A once-authorized subscription is revoked while buffered. The next read reveals no protected payload or existence. An unrecognized filter returns typed failure rather than broadening the audience. For the security evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
