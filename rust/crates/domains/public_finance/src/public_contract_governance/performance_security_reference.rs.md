<!-- Performance Security Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the performance security reference contract for Public Finance `public_contract_governance`. Planned target `src/public_contract_governance/performance_security_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1984. No Rust crate exists here at this pin. The pinned owner design declares `src/public_contract_governance/performance_security_reference.rs` at line 1984.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Use the versioned qualified performance security reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Performance Security Reference
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible performance security reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. File-specific assertion: Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Use synthetic typed records only; verify no owner mutation is inferred from this result.
