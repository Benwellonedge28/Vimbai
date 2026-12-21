# Ownership

This file owns the segregation of duties contract for Purchases `security`. The planned target `src/security/segregation_of_duties.rs` appears in the [pinned master](../../PURCHASES-DESIGN.md) at source line 2667.

Exact owning design pin: [rust/crates/domains/purchases/PURCHASES-DESIGN.md:2667](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/purchases/PURCHASES-DESIGN.md#L2667).

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For segregation of duties, carry security data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** An ordinary procurement administration report stores externally issued preparer and reviewer-document metadata independently without assigning roles or enforcing permissions.

# Integration

```text
authorized purchase-event evidence and current audience
   ↓
segregation of duties
   ↓
owned inventory, payables and reporting interfaces
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible segregation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P03](../../PURCHASES-ACCEPTANCE-176.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional invoice preparation note and missing independent approver reference. Reader reports prepared note, approval unknown, no authorization.

Original acceptance trace: `rust/crates/domains/purchases/PURCHASES-ACCEPTANCE-176.md#p03`. This is design qualification only; execution and owner acceptance remain NotRun.
