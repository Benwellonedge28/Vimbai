<!-- Qualify service hours in departmental allocation drivers / labour; planned design only, no implementation claimed. -->

# Ownership

This file owns service hours administrative evidence status, stable source links and retained decisions in departmental allocation drivers / labour.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind accepted service workload by provider and beneficiary IDs with no private personal details. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped allocation drivers / labour source references
   ↓
Qualify service hours in departmental allocation drivers / labour
   ↓
Authorized departmental allocation drivers / labour reviewer
~~~

# Scalability

Page by the stable service hours identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior service hours readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-06: Worker splits one approved workload 60/40 across two departments. Expected: Exact authorized assignment shares conserve one workload and do not duplicate hours. HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. At Rev176 D135-C, verify the exact service hours evidence and independent status. **Service contract, request and fulfillment (NotRun).** Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes.
