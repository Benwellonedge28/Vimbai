# Ownership

This file owns the historical price lookup contract for Catalogue `examples`. The planned target `examples/historical_price_lookup.rs` appears in the [pinned master](../CATALOGUE-DESIGN.md) at source line 3028.

Exact planned placement: [pinned master](../CATALOGUE-DESIGN.md) at source line 3028; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Use owned synthetic fixtures for historical price lookup; report exact coverage and inputs. No actual fulfillment, machine control or external partner actions.

Reconciliation rule: The example reads historical quoted amounts by exact catalogue price revision and currency without asserting settlement.

# Integration

```text
pinned catalogue snapshot and public or scoped search policy
   ↓
historical price lookup
   ↓
authorized query and publication review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible historical price lookup work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A listed notebook amount USD2.50 at edition 2 changes to USD3.00 at edition 3; lookup edition 2 still returns USD2.50 and no sale.

Apply [S](../CATALOGUE-ACCEPTANCE-160.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
