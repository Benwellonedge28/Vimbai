# Ownership

This file owns the verification contract for Public Finance `natural_resources`. Planned target `src/natural_resources/verification.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2046. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Verification binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Resource-programme evidence qualifies the exact reported measurement or milestone identity, never an appraisal name alone.

# Integration

```text
qualified award, contract, project and asset records
   ↓
verification
   ↓
public resource oversight and evidence intake
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Three milestone references are present but evidence exists for two; verification reports two observed, one unresolved, no asset recognition.

Apply [H](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#h) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
