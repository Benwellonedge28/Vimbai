<!-- Consumer Protection Reference completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `jurisdiction::consumer_protection_reference` Contracts boundary. Implement it at `src/jurisdiction/consumer_protection_reference.rs` after the corresponding qualified gates are available. The pinned owner design declares `src/jurisdiction/consumer_protection_reference.rs` at line 2006.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Preserve qualified confirmed obligation references without deciding applicability locally. An address or a received application is not a competent confirmed determination.

# Integration

~~~text
competent and authorized assessment owner
   ↓
Consumer Protection Reference completeness evidence
   ↓
Contracts applicability and evidence validation
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish ApplicabilityUnknown / AuthorityUnavailable. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `jurisdiction_ref, requirement_edition, effective_interval, evidence_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

**Proposed; NotRun.** NotRun. Record an externally acknowledged licensing request without operative approval. The acknowledgement remains visible but cannot satisfy an approval prerequisite. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `jurisdiction_ref`, `requirement_edition`, `effective_interval` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
