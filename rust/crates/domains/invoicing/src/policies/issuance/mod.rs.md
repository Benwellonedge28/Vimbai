# Ownership

This file owns the policies / issuance module surface contract for Invoicing `policies/issuance`. The planned target `src/policies/issuance/mod.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at pinned source line 2079.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Expose declared child interfaces: `approval_policy.rs`, `cancellation_policy.rs`, `issuance_policy.rs`, `numbering_policy.rs`. Import is inert and cannot approve or move money.

Keep policy applicability, independent prerequisites and durable issue status distinct.

# Integration

```text
issued original and reviewed correction/approval inputs
   ↓
policies / issuance module surface
   ↓
qualified correction and dispute review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible policies / issuance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Signed number policy and scope allow review of a draft but external qualification missing; no evidence of final issue. Confirmed issue for another revision remains unrelated.

Shared acceptance context: Apply [P](../../../INVOICING-ACCEPTANCE-159.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
