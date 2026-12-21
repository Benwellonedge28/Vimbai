# Ownership

This file owns the industry module surface contract for Costing `industry`. Planned target `src/industry/mod.rs` appears in the [pinned master](../../COSTING-DESIGN.md) at source line 2399.

Exact repository placement verified against pinned master line 2399; planned design only, not implementation evidence.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

A sector profile declares its source references, approved owner and cost basis without granting authority over the sector or hiding missing data. Apply privacy policy to references that can expose person-level data. Declare only these mapped child interfaces: `agriculture/`, `construction/`, `custom/`, `education/`, `extractive/`, `financial_services/`, `healthcare/`, `industry_costing_profile.rs`, `manufacturing/`, `technology/`, `transport/`, `utilities/`. Registration does not execute work.

Reconciliation rule: Industry profile catalogues are opaque owner-defined descriptors and do not alter measured cost, initiate physical work, or select a universal accounting method. Exact direct descriptors: agriculture/, construction/, custom/, education/, extractive/, financial_services/, healthcare/, industry_costing_profile.rs, manufacturing/, technology/, transport/, utilities/.

# Integration

```text
industry profile and qualified source inputs
   ↓
industry module surface
   ↓
sector-specific cost object consumers
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate industry module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnsupportedProfile`, `ScopeMismatch`, `ReferenceMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProfileId`, `ProfileRevision`, `Scope`, `CostObjectId`, `Unit`, `Currency`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two stationery producers use different approved cost profiles for the same period; retain the profile identities and any incomplete observation rather than imposing a shared cost method.

Use [N](../../COSTING-ACCEPTANCE-149.md#n) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
