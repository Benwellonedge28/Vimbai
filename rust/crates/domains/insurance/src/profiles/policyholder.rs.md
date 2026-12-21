<!-- Qualify policyholder in insurance profiles; planned design only, no implementation claimed. -->

# Ownership

This file owns policyholder administrative evidence status, stable source links and retained decisions in insurance profiles.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. For policyholder, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped profiles source references
   ↓
Qualify policyholder in insurance profiles
   ↓
Authorized insurance profiles reviewer
~~~

# Scalability

Page by the stable policyholder identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior policyholder readback state unchanged. Never infer a pass.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I01, verify the exact policyholder evidence and independent status. An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B.
