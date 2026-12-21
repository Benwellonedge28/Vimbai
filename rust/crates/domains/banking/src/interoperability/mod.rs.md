# Ownership

This file owns the interoperability module surface contract for Banking `interoperability`. The planned target `src/interoperability/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2696.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Observe only explicit allowed read scopes using approved connectors and no credential exposure. Recheck current permission before refresh or export. Do not call arbitrary destinations or request bank transfers/authorizations from read scopes. Expose declared child interfaces: `account_type_mapping.rs`, `banking_interchange_profile.rs`, `compatibility_assessment.rs`, `evidence_export.rs`, `export_manifest.rs`, `export_request.rs`, `export_validation.rs`, `identifier_mapping.rs`, `outstanding_export.rs`, `provider_mapping.rs`, `reconciliation_export.rs`, `relationship_export.rs`, `schema_reference.rs`, `standard_version_reference.rs`, `statement_export.rs`, `transaction_code_mapping.rs`, `transaction_export.rs`. Import is inert and cannot approve or move money.

# Integration

```text
authorized read-only bank source, scoped account grant and provider contract
   ↓
interoperability module surface
   ↓
bounded banking data adapter
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2696) declares this planned module, not an active implementation. Extend [G](../../BANKING-ACCEPTANCE-157.md#g) using isolated synthetic fixtures only.

Authorized and no-longer-authorized scoped envelopes are separate. The refused envelope yields no record identity or metadata in interoperable output.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
