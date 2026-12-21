# Ownership

This file owns the institutional module surface contract for Treasury `institutional`. The planned target `src/institutional/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 879.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `financial_institutions/`, `foundations/`, `insurance/`, `pension/`. Import is inert and cannot approve or move money.

The institutional facade preserves each child profile kind and its original scope edition; no mandate or cash availability is inferred from the profile label.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
institutional module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutional module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic foundation F and pension institution P share a name but have different scoped records; each observation remains attached to its original institution, and neither yields a payment or permission.

Apply [K](../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
