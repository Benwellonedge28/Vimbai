<!-- Qualify request rejection in departmental service requests; planned design only, no implementation claimed. -->

# Ownership

This file owns request rejection administrative evidence status, stable source links and retained decisions in departmental service requests.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record permitted refusal reason and preserve proposal; no capacity remains reserved unless an independent claim exists. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped service requests source references
   ↓
Qualify request rejection in departmental service requests
   ↓
Authorized departmental service requests reviewer
~~~

# Scalability

Page by the stable request rejection identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior request rejection readback state unchanged. Never infer a pass.

# Serialization

Versioned boundary fields: `request_id`, `revision`, `service_ref`, `quantity`, `unit`, `provider_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** At Rev176 D135-C, verify the exact request rejection evidence and independent status. **Service contract, request and fulfillment (NotRun).** Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes.
