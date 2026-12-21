<!-- Qualify member investment election in pensions investment integration; planned design only, no implementation claimed. -->

# Ownership

This file owns member investment election administrative evidence status, stable source links and retained decisions in pensions investment integration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. For member investment election, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped investment integration source references
   ↓
Qualify member investment election in pensions investment integration
   ↓
Authorized pensions investment integration reviewer
~~~

# Scalability

Page by the stable member investment election identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior member investment election readback state unchanged. Never infer a pass.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P04, verify the exact member investment election evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
