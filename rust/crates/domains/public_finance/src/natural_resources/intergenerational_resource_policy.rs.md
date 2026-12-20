<!-- Public_Finance intergenerational resource policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the intergenerational resource policy contract for Public Finance `natural_resources`. Planned target `src/natural_resources/intergenerational_resource_policy.rs` appears in the pinned master at source line 2045. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Use the versioned qualified intergenerational resource policy; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Public_Finance intergenerational resource policy contract
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible intergenerational resource policy inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Compare an explicit exact zero intergenerational resource policy from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
