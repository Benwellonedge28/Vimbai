# Ownership

This file owns the legal module surface contract for Receivables `legal`. The planned target `src/legal/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 1813.

Exact owning design pin: [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:1813](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L1813).

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `enforceability_evidence.rs`, `insolvency/`, `legal_authority_binding.rs`, `legal_claim_reference.rs`, `legal_hold_binding.rs`, `limitation_period_binding.rs`, `proceedings/`. Import is inert and cannot approve or move money.

**File-specific invariant:** Legal record catalogue exposes opaque proceeding, source obligation and supplied legal-review references distinct from legal conclusions or recognition. Exact local direct children: legal_claim_reference.rs, legal_authority_binding.rs, enforceability_evidence.rs, limitation_period_binding.rs, legal_hold_binding.rs, proceedings/mod.rs, insolvency/mod.rs. Direct owner-local child contracts: `enforceability_evidence.rs.md`, `insolvency/mod.rs.md`, `legal_authority_binding.rs.md`, `legal_claim_reference.rs.md`, `legal_hold_binding.rs.md`, `limitation_period_binding.rs.md`, `proceedings/mod.rs.md`.

# Integration

```text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
legal module surface
   ↓
account ageing and supervised collection review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible legal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../RECEIVABLES-ACCEPTANCE-158.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock proceedings have same case label but separate original IDs, one lacking review pointer. Read view preserves independent metadata and starts no enforcement or payment.

Original acceptance trace: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
