# lib.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate `vimbai_books`. Built so far: the money a Book keeps, in `configuration/settings`. It was begun before its phase (P21) because the Currency step needed one place that says which money a Book keeps. The rest of [the design](../BOOKS-DESIGN.md) is still to build.

# Ownership

This file owns the lib contract for Books `src`. The planned target `src/lib.rs` appears in the [pinned master](../BOOKS-DESIGN.md) at source line 289.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:289](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L289).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For lib, bind the src record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

**File-specific invariant:** The Books crate root declares exact owner-local foundation, contracts, catalogue, lifecycle, administrative report and other named interfaces; import cannot create or mutate a Book, grant rights, access contents, or report an independently unverified outcome. Profile identity and historical Book revision remain distinct, and administrative descriptors are scoped and read-only. Direct owner-local child contracts: `backup/mod.rs.md`, `capabilities/mod.rs.md`, `collections/mod.rs.md`, `compatibility/mod.rs.md`, `components/mod.rs.md`, `concurrency/mod.rs.md`, `configuration/mod.rs.md`, `container/mod.rs.md`, `contracts/mod.rs.md`, `diagnostics/mod.rs.md`, `errors/mod.rs.md`, `foundation/mod.rs.md`, `lifecycle/mod.rs.md`, `membership/mod.rs.md`, `migration/mod.rs.md`, `navigation/mod.rs.md`, `observability/mod.rs.md`, `organisation/mod.rs.md`, `ownership/mod.rs.md`, `policies/mod.rs.md`, `portability/mod.rs.md`, `provisioning/mod.rs.md`, `recovery/mod.rs.md`, `registry/mod.rs.md`, `relationships/mod.rs.md`, `resources/mod.rs.md`, `restoration/mod.rs.md`, `retention/mod.rs.md`, `security/mod.rs.md`, `snapshots/mod.rs.md`, `synchronisation/mod.rs.md`, `types/mod.rs.md`, `verification/mod.rs.md`.

# Integration

```text
authorized Book creation context and profile catalogue
   ↓
lib
   ↓
Book registry and consuming applications
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B01](../BOOKS-ACCEPTANCE-167.md#b01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy catalogue includes Personal and Household descriptors with distinct stable type IDs and one unknown legacy type. Root descriptor inventory retains both named profiles and explicit Unknown for the legacy descriptor; no Book created, no content read, no rights changed, and an incomplete inspection retains its unresolved status.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b01`. This is design qualification only; execution and owner acceptance remain NotRun.
