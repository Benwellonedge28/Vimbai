# Ownership

This file owns the verification contract for Public Finance `decentralisation`. Planned target `src/decentralisation/verification.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1680. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Track donor restriction, allocation and receipt independently by both authorities. A grant award or outgoing instruction does not show money reached the recipient. Allocation conserves exact total plus explicit unassigned amount in one currency and does not execute transfers. Verification binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Verify administrative financial responsibilities against externally supplied owner-authorized scope and version; imported totals never decide who owns a service.

# Integration

```text
qualified fund terms and intergovernmental evidence
   ↓
verification
   ↓
fund-control and receiving authority review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityUnproved`, `CounterpartyUnverified`, `AllocationMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FundId`, `SourceGovId`, `DestinationGovId`, `Currency`, `EligibilityRef`, `AllocatorEdition`, `ApprovalRef`, `ReceiptRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Owner records district A responsibility for planning and district B for reporting on shared project P. Verify those references separately; an equal A/B budget amount cannot swap responsibilities.

Original acceptance context: Apply [E](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#e) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
