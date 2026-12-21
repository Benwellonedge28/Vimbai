<!-- Qualify reinsurance counterparty input in insurance risk integration; planned design only, no implementation claimed. -->

# Ownership

This file owns reinsurance counterparty input administrative evidence status, stable source links and retained decisions in insurance risk integration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For reinsurance counterparty input, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped risk integration source references
   ↓
Qualify reinsurance counterparty input in insurance risk integration
   ↓
Authorized insurance risk integration reviewer
~~~

# Scalability

Page by the stable reinsurance counterparty input identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reinsurance counterparty input readback state unchanged. Never infer a pass.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 I06, verify the exact reinsurance counterparty input evidence and independent status. Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically.
