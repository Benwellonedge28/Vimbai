# Foundation path crosswalk (proposed)
| Original proposed files | Candidate destination | Gate |
|---|---|---|
| foundation/context.rs, reporting_scope.rs | api/commands.rs, queries.rs | Canonical scope and trusted context |
| foundation/identifiers.rs | api/commands.rs, engine/recognition_identity.rs | Reuse canonical IDs; accounting occurrence identity only |
| foundation/accounting_basis.rs, policy_reference.rs | policy/resolution.rs, versions.rs | Pin framework and policy |
| foundation/effective_time.rs | temporal/as_of.rs | Common time types |
| foundation/evidence_reference.rs | execution/ports.rs | Authoritative evidence references |
| foundation/capabilities.rs, outcomes.rs | api/capabilities.rs, outcomes.rs | Neutral versioned contract |
| contracts/commands.rs, queries.rs | api/commands.rs, queries.rs | Single logical interface |
| contracts/events.rs | execution/submission.rs | Receipt-bound events via existing event contract |
| contracts/posting_intent.rs | engine/posting_intent.rs | Accounting effects and rationale |
| contracts/posting_receipt.rs | execution/outcome_resolution.rs | Consume receipt, never mint it |
| contracts/report_snapshot.rs | temporal/as_of.rs, statements/definitions.rs | Snapshot and policy binding |
| contracts/compatibility.rs | compatibility/legacy_api.rs | Verify callers |
| ports/ledger.rs, persistence.rs, authorisation.rs, currency.rs, evidence.rs, clock.rs, resource_budget.rs, domain_events.rs | execution/ports.rs | Discover existing contracts before wrappers; no parallel infrastructure |
| principles/conceptual_framework/*, assumptions/* | policy and engine | Preserve each capability; exact allocation pending |

No existing path removal authorised. Resolve signatures, tests and caller compatibility before migration.
