# Ownership

This file owns the key reference contract for Data `security`. The planned target `src/security/key_reference.rs` appears in the [pinned master](../../DATA-DESIGN.md) at source line 647.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:647](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L647).

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. For key reference, carry security data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Data retains opaque key-provider reference and edition separate from current owner qualification; mere reference presence grants no dataset access, no secret contents are stored in diagnostic record.

# Integration

```text
scoped datasets and permitted evidence summaries
   ↓
key reference
   ↓
authorized export and verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible key reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D04](../../DATA-ACCEPTANCE-176.md#d04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy dataset D@2 has key-reference result for D@1 only. Expected stale reference, no protected read or write, NotRun.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d04`. This is design qualification only; execution and owner acceptance remain NotRun.
