# budget_register.rs design contract

**Contract:** TRUST7-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/budget_register.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Maintain scoped revisioned plan identity and exact approvals, not live balance ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetRevisionConflict retains prior state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-064-A1

One of two competing amendments wins at same predecessor. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Budget variance preserves department lines and explicit zero

### Ownership

This file owns dimensional budget line identity and variance.

### Does not own

This file does not own recognizing actuals or editing Accounting reports.

### Invariants

Legacy map keys actuals by account and missing can become zero. Qualified lines separate stable department, account, Book, currency, period and edition. Actual counts once under qualified allocation; measured zero and unknown actual are distinct.

### Integration

~~~text
Approved budget and measured actual snapshot
   ↓
Budget variance preserves department lines and explicit zero
   ↓
Variance review
~~~

### Scalability

Page complete evidence without account-only dedupe.

### Determinism

Pin original line/department and actual cut.

### Resource safety

Use exact Money, never fill protected absent actual.

### Errors

CoverageUnknown, DimensionMismatch, DuplicateAllocation.

### Serialization

Plan/line/account/department IDs plus amount and qualification.

### Testing

**Proposed; NotRun.** Two departments share account 4000, keep distinct actual and explicit zero plan after update.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the budget register module surface contract for Budgeting `budget_register`. The planned target `src/budget_register/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 420.

The future planned module rust/crates/domains/budgeting/src/budget_register/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 420.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `budget_archive.rs`, `budget_hierarchy.rs`, `budget_index.rs`, `budget_listing.rs`, `budget_lookup.rs`, `budget_query.rs`, `budget_register.rs`, `budget_registration.rs`, `budget_relationship.rs`, `budget_search.rs`, `register_validation.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](budget_register.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Separate registry record identity, source edition and superseded revision history from any approved operational budget. Existing flat implementation and public import paths remain authoritative until reviewed compatibility proof supports an atomic source move. Direct child designs (not source): [budget_archive.rs.md](budget_register/budget_archive.rs.md), [budget_hierarchy.rs.md](budget_register/budget_hierarchy.rs.md), [budget_index.rs.md](budget_register/budget_index.rs.md), [budget_listing.rs.md](budget_register/budget_listing.rs.md), [budget_lookup.rs.md](budget_register/budget_lookup.rs.md), [budget_query.rs.md](budget_register/budget_query.rs.md), [budget_register.rs.md](budget_register/budget_register.rs.md), [budget_registration.rs.md](budget_register/budget_registration.rs.md), [budget_relationship.rs.md](budget_register/budget_relationship.rs.md), [budget_search.rs.md](budget_register/budget_search.rs.md), [register_validation.rs.md](budget_register/register_validation.rs.md).

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
budget register module surface
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible budget register module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Register toy budget B1 revision 2 and B1 revision 3 with shared title; read both historical editions distinctly, compare existing and future facade result metadata, no activation/approval or financial mutation.


Apply [A](../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
