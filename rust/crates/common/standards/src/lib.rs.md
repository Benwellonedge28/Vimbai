## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate root. Standards are held by reference only: who issued each, its editions, and when each applies. Published, adopted and applicable are three facts, and none follows from another. Whether a set of books complies is not decided here.

# Ownership

This file owns the lib contract for Standards `src`. The planned target `src/lib.rs` appears in the [pinned master](../STANDARDS-DESIGN.md) at source line 368.

Exact owning design pin: [rust/crates/common/standards/STANDARDS-DESIGN.md:368](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/standards/STANDARDS-DESIGN.md#L368).

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. For lib, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

**File-specific invariant:** Root catalogue descriptor exposes stable standard reference identities and explicit publisher/edition scope but does not adopt or enforce a standard. Preserve absent, ambiguous and qualified-reference statuses.

# Integration

```text
verified publisher identity and controlled catalogue records
   ↓
lib
   ↓
standards catalogue and common consumers
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S01](../STANDARDS-ACCEPTANCE-172.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictitious publishers use same title; root catalogue query returns ambiguous candidates without inferring standard adoption, compliance or accounting effects.

Original acceptance trace: `rust/crates/common/standards/STANDARDS-ACCEPTANCE-172.md#s01`. This is design qualification only; execution and owner acceptance remain NotRun.
