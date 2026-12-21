# Ownership

This file owns the cross account access verification fixture for Banking `tests/security`. The planned target `tests/security/cross_account_access.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 3208.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:3208](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L3208).

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Exercise cross account access with inert source, scoped IDs, qualified expected values and a failing case. Compare exact original evidence; no real connector or funds movement.

**File-specific invariant:** File-specific design boundary preserves proposed fixture checks original account-scope references and supplied coverage descriptors, no real account or permission attempt. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
cross account access
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cross account access work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentRevoked`, `ProviderUnsupported`, `AccessDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConnectionId`, `AccountScope`, `ProviderRef`, `ConsentRef`, `GrantEdition`, `Capability`, `ObservedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../BANKING-ACCEPTANCE-157.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock account descriptions share nickname but distinct opaque IDs. Assert admitted metadata stays exact and no unrelated account content appears.

Original acceptance trace: `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
