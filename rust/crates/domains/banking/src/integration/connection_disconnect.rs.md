# Ownership

This file owns the connection disconnect contract for Banking `integration`. The planned target `src/integration/connection_disconnect.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1039.

Exact planned location: [pinned master](../../BANKING-DESIGN.md) line 1039; design only, not implementation or execution evidence.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Carry connection disconnect with the exact named integration record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Reconciliation rule: A supplied disconnect request and independently observed disconnect outcome are distinct records; recording either is not a network operation. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
connection disconnect
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible connection disconnect work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): C1 has requested disconnect D1 with no outcome while C2 has supplied completed outcome D2; display pending and observed-complete distinctly.

Apply [G](../../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
