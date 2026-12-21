# Ownership

This file owns the accounts module surface contract for Banking `accounts`. The planned target `src/accounts/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 630.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `account_capability.rs`, `account_classification.rs`, `account_currency.rs`, `account_definition.rs`, `account_history.rs`, `account_identity.rs`, `account_mapping.rs`, `account_name.rs`, `account_registry.rs`, `account_restriction.rs`, `account_status.rs`, `bank_account.rs`, `categories/`, `lifecycle/`, `mapping/`. Import is inert and cannot approve or move money.

# Integration

```text
qualified institution and account evidence
   ↓
accounts module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible accounts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L630) declares this planned module, not an active implementation. Extend [A](../../BANKING-ACCEPTANCE-157.md#a) using isolated synthetic fixtures only.

Same masked accounts across Books remain distinct at frozen cut. Present only the requested scoped account and authorized rename history, not unrelated ownership or balances.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
