# Ownership

This file owns the verification contract for Public Finance `offline`. Planned target `src/offline/verification.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3451. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Atomic owner qualification is required for effects and idempotency. An offline approval or sync acknowledgement is provisional until the current fenced writer, period and authority are confirmed. A lost reply must resolve by original operation; no automatic money movement. Verification binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

# Integration

```text
original scoped operation and qualified owner effect evidence
   ↓
verification
   ↓
durable fiscal coordination and replay
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `AuthorityRevoked`, `RevisionConflict`, `RestoreBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `AuthorityEdition`, `FiscalPeriod`, `CommitReceipt`, `OriginSequence`, `Outcome`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [Q](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L3451). This file documents a planned module, not current runtime behavior. Extend [Q](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#q) with an isolated synthetic fixture:

Two USD60 requests against USD100 cannot both reserve. After the winning reply is lost, read the original scoped outcome without another reservation; reject expired offline evidence.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
