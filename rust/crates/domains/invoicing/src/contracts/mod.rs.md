<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `accounting_provider.rs`, `commands.rs`, `identity_provider.rs`, `numbering_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `pricing_provider.rs`, `queries.rs`, `repository.rs`, `taxation_provider.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 422.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Expose declared child interfaces: `accounting_provider.rs`, `commands.rs`, `identity_provider.rs`, `numbering_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `pricing_provider.rs`, `queries.rs`, `repository.rs`, `settlement_provider.rs`, `taxation_provider.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `accounting_provider.rs`, `commands.rs`, `identity_provider.rs`, `numbering_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `pricing_provider.rs`, `queries.rs`, `repository.rs`, `taxation_provider.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified customer, exact source lines and authorized issuance
   ↓
Src Contracts composition boundary
   ↓
immutable issued invoice and document views
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number. Exercise the composition with the verified neighboring interfaces `accounting_provider.rs`, `commands.rs`, `identity_provider.rs`, `numbering_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `pricing_provider.rs`, `queries.rs`, `repository.rs`, `taxation_provider.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
