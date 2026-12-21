# Ownership

This file owns the providers / contracts module surface contract for Banking `integration/contracts`. The planned target `src/providers/contracts/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1054.

Corrected exact owner-local location: [pinned master](../../../BANKING-DESIGN.md) line 1054. Archive used an incorrect integration namespace; this is a provider descriptor design, not external execution.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Expose declared child interfaces: `account_balance.rs`, `account_discovery.rs`, `consent_management.rs`, `provider_reconciliation.rs`, `statement_fetch.rs`, `transaction_fetch.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Publish one canonical administrative family index only after the complete named child-record design set is placed in the provider owner directory; expose distinct snapshot, observation, consent and reconciliation metadata categories without inferring runtime availability. Named direct children: `account_balance.rs`, `account_discovery.rs`, `consent_management.rs`, `provider_reconciliation.rs`, `statement_fetch.rs`, `transaction_fetch.rs`.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
providers / contracts module surface
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible providers / contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalogue lists all six contract child references and their documentary revisions; remove one and the family is marked Incomplete rather than representing full design closure.

Apply [G](../../../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
