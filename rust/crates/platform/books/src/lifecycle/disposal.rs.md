# Ownership

This file owns the disposal contract for Books `lifecycle`. The planned target `src/lifecycle/disposal.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 601.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For disposal, bind the lifecycle record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

A Book disposal request remains administrative intent until separately confirmed by the lifecycle owner; no historical record is removed by labeling it requested.

# Integration

```text
authorized Book creation context and profile catalogue
   ↓
disposal
   ↓
Book registry and consuming applications
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible disposal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Book B has disposal request Q and no owner confirmation; history remains listed, lifecycle shows requested.

Apply [B01](../../BOOKS-ACCEPTANCE-167.md#b01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `disposal.rs`. Tested by `a_request_removes_nothing_until_confirmed`.
