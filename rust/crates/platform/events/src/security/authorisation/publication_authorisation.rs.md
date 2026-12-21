# Ownership

This file owns the publication authorisation contract for Events `security/authorisation`. The planned target `src/security/authorisation/publication_authorisation.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 1843.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1843](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1843).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Evaluate only approved typed filter operations, with bounds and no arbitrary program or external probing. Apply authorization before metadata, matching and pagination. Expired grants cannot be reused to reveal protected source names or counts. Qualify publication authorisation against current authority for the exact audience and artifact edition. A stale grant or review cannot authorize a new effect.

**File-specific invariant:** Publication review-evidence description references original event/operation identity and review edition; no actual publication or permission. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
current scope and approved declarative filters
   ↓
publication authorisation
   ↓
authorized projection and access review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible publication authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `PolicyUnavailable`, `UnsupportedFilter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `Scope`, `DecisionRef`, `SchemaRef`, `PolicyEdition`, `Projection`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../../EVENTS-ACCEPTANCE-156.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** E1/v2 request and review v1, not qualified, no event emitted.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
