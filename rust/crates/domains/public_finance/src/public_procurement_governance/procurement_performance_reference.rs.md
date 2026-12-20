<!-- Public_Finance procurement performance reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the procurement performance reference contract for Public Finance `public_procurement_governance`. Planned target `src/public_procurement_governance/procurement_performance_reference.rs` appears in the pinned master at source line 1967. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Use the versioned qualified procurement performance reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Public_Finance procurement performance reference contract
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible procurement performance reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: For procurement performance reference, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
