# Ownership

This file owns the duplicate invoice verification fixture for Procurement `tests/security`. The planned target `tests/security/duplicate_invoice.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 3059.

Exact owning design pin: [rust/crates/domains/procurement/PROCUREMENT-DESIGN.md:3059](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/procurement/PROCUREMENT-DESIGN.md#L3059).

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use synthetic scoped vendors, inert bids and no real external activity; assert independent owner outcomes and exact accepted quantities rather than absence of an exception. Show Blocked or NotRun for missing capabilities. Use isolated synthetic evidence for duplicate invoice; assert exact qualified state, owner receipts and coverage. No live counterparties, vehicle or stock movement.

**File-specific invariant:** A duplicate invoice fixture preserves original supplier invoice identity and independent receipt rather than creating a second payable or counting the amount twice.

# Integration

```text
inert scoped procurement fixtures
   ↓
duplicate invoice
   ↓
independent acceptance evidence
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible duplicate invoice work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `CapabilityUnavailable`, `AssertionFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Scope`, `SourceRevisions`, `ExpectedOutcome`, `ResourceBudget`, `RunStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../PROCUREMENT-ACCEPTANCE-161.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic invoices share original source reference I and USD30, one repeated delivery. Expected one original invoice reference, no extra payable or posting, no payment, NotRun.

Original acceptance trace: `rust/crates/domains/procurement/PROCUREMENT-ACCEPTANCE-161.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
