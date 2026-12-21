# Ownership

This file owns the direct bank contract for Banking `integration/profiles`. The planned target `src/providers/profiles/direct_bank.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1064.

Corrected exact owner-local location: [pinned master](../../../BANKING-DESIGN.md) line 1064. Archive used an incorrect integration namespace; this is a provider descriptor design, not external execution.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Carry direct bank with the exact named providers / profiles record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Reconciliation rule: An administrative provider profile identifies one declared institution reference and its published metadata edition; identical branding does not establish shared institution identity.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
direct bank
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible direct bank work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic profiles A and B have the label "Example Bank" but separate institution references; a report returns two profile rows, neither inferred to be the other's historical edition.

Apply [G](../../../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
