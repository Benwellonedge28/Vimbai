<!-- Collateral Agreement Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `collateral::collateral_agreement_reference` Contracts boundary. Implement it at `src/collateral/collateral_agreement_reference.rs` after the corresponding qualified gates are available. The pinned owner design declares `src/collateral/collateral_agreement_reference.rs` at line 1364.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Identify instrument, governing edition and effective scope, independently of property custody. Verify exact scope; agreement does not imply custody, enforcement, collection or release.

# Integration

~~~text
competent instrument and asset evidence owners
   ↓
Collateral Agreement Reference evidence boundary
   ↓
Contracts encumbrance and exposure views
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish CoverageUnknown / EvidenceMismatch. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `instrument_id, edition, covered_ref, currency, owner_disposition`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

**Proposed; NotRun.** **NotRun.** Guarantee covers obligation A up to USD100; replace unrelated collateral item B. No claim or expansion of A qualifies without operative evidence. USD100 on a second Book is not a matching coverage receipt. At the collateral agreement reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Identify instrument, governing edition and effective scope, independently of property custody. Compare source result, not an inferred write.
