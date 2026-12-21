# Ownership

This file owns the compliance evidence contract for Payments `compliance`. The planned target `src/compliance/compliance_evidence.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2170.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 2170 for `rust/crates/domains/payments/src/compliance/compliance_evidence.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Compliance evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

Reconciliation rule: Evidence catalogue retains external owner review reference and independently recorded coverage qualifier separate from any compliance conclusion.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
compliance evidence
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible compliance evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock review R1 and R2 share title; R1 has missing evidence pointer, R2 has supplied pointer. Readout shows missing and linked status without certification.

Case trace: [u](../../PAYMENTS-ACCEPTANCE-158.md#u).

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
