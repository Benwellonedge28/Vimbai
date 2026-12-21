# Ownership

This file owns the providers / profiles module surface contract for Banking `integration/profiles`. The planned target `src/providers/profiles/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1063.

Corrected exact owner-local location: [pinned master](../../../BANKING-DESIGN.md) line 1063. Archive used an incorrect integration namespace; this is a provider descriptor design, not external execution.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Expose declared child interfaces: `aggregator.rs`, `custom_provider.rs`, `direct_bank.rs`, `file_based.rs`, `manual.rs`, `mobile_money.rs`, `open_banking.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Publish one canonical provider-profile family index with independently named profile types and document revisions; availability of a profile description is not provider readiness. Named direct children: `aggregator.rs`, `custom_provider.rs`, `direct_bank.rs`, `file_based.rs`, `manual.rs`, `mobile_money.rs`, `open_banking.rs`.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
providers / profiles module surface
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible providers / profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalogue has seven profile design references and no supplied availability outcome. Report complete design inventory only; runtime availability remains NotRun.

Apply [G](../../../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
