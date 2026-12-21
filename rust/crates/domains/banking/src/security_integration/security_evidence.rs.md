# Ownership

This file owns the security evidence contract for Banking `security_integration`. The planned target `src/security_integration/security_evidence.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2430.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:2430](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2430).

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Security evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

**File-specific invariant:** Only opaque independent evidence-document metadata for an ordinary synthetic statement review is recorded; credential values and private account details are excluded.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
security evidence
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible security evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Event E is externally reported with review pointer and no qualification result. Reader returns allowed metadata only, rejects credential payload and no account effect.

Original acceptance trace: `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
