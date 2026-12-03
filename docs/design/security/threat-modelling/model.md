# Threat record and attack-surface schema
Status: D2 candidate; proposed interfaces, not existing code. Authority: DESIGN.md. Own canonical threat representation; consume shared IDs and digest contracts after reconciliation.

```rust
#![forbid(unsafe_code)]
struct ModelKey { component: String, revision: String, profile: String, policy_revision: String }
struct Asset { id: String, owner: String, classification: String, failure_domain: String }
struct Boundary { id: String, from: String, to: String, enforcement_owner: String }
struct EntryPoint { id: String, boundary: String, protocol: String, operation: String, asset_ids: Vec<String> }
struct Threat { id: String, entry: String, actor_capability: String, preconditions: Vec<String>, impacts: Vec<Impact>, controls: Vec<String>, recovery_owner: String }
enum Impact { Confidentiality, Integrity, Availability, Privacy, FinancialIntegrity }
enum Disposition { Open, Mitigated { evidence_ids: Vec<String> }, Accepted { approval_id: String }, NotApplicable { rationale: String } }
struct Model { key: ModelKey, assets: Vec<Asset>, boundaries: Vec<Boundary>, entries: Vec<EntryPoint>, threats: Vec<Threat> }
enum ModelError { InvalidId, DuplicateId, MissingReference, UnknownSchema, BudgetExhausted, Unauthorized, StaleRevision }
```
IDs are opaque, scoped to model and stable across revisions; never use display labels as authority. Strings are proposed interchange representations, not permission to bypass typed domain IDs. Validate nonempty identifiers, unique keys, referential integrity, registered classifications and protocol versions. Unknown required schema fields block review; optional extension data is preserved. Canonical ordering by ID, explicit schema version and canonical digest; no secret values, customer records or credentials in models. Restricted topology is encrypted and access scoped. Stream records with configurable memory and input budgets; reject overflow and partial results. Persist immutable revisions and atomically publish current pointer only after validation; failed writes leave prior revision intact.

## Acceptance
TM-06: duplicate ID rejected. TM-07: dangling boundary rejected. TM-08: shuffled input yields same canonical digest. TM-09: unknown required schema rejected. TM-10: interrupted write retains previous revision. TM-11: resource exhaustion returns explicit incomplete outcome.
