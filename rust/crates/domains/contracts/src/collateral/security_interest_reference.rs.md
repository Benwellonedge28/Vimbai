<!-- Security Interest Reference completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `collateral::security_interest_reference` Contracts boundary. Implement it at `src/collateral/security_interest_reference.rs` after the corresponding qualified gates are available. The pinned owner design declares `src/collateral/security_interest_reference.rs` at line 1367.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Preserve third-party authority record and edition, with perfection status explicit. Verify exact scope; agreement does not imply custody, enforcement, collection or release.

# Integration

~~~text
competent instrument and asset evidence owners
   ↓
Security Interest Reference completeness evidence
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

**Proposed; NotRun.** NotRun. Guarantee covers obligation A up to USD100; replace unrelated collateral item B. No claim or expansion of A qualifies without operative evidence. USD100 on a second Book is not a matching coverage receipt. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `edition`, `covered_ref`, `currency` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
