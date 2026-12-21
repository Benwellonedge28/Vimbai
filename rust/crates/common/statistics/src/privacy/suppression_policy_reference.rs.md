<!-- Statistics suppression policy reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the suppression policy reference contract for Statistics `privacy`. Planned Rust target `src/privacy/suppression_policy_reference.rs`. The pinned Statistics design declares it at source line 1432; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply authorized output policy including small cells without reporting hidden raw values. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized approved disclosure policy
   ↓
Statistics suppression policy reference contract
   ↓
Protected aggregate statistics outputs
~~~

# Scalability

No semantic limit is imposed on legitimate privacy data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved schema/model, scoped immutable dataset provenance and stable concern key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Validate in isolated scoped fixtures and preserve old wire behavior; disclose only authorized aggregated values.

# Errors

Use typed SchemaUnsupported / ScopeDenied / MappingConflict / NotRun outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `purpose`, `scope`, `budget_ref`, `sensitivity_ref`, `decision`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** **Compatibility, disclosure and independent verification (NotRun).** Keep Common's existing standard-normal call shape and documented use by current consumers. At a new numerical boundary preserve legacy output separately from approved unit/domain/tolerance compatibility. Same count/sum with one row mapped to a restricted Book fails cutover; suppression cannot expose the protected value through diagnostics. Benchmarks check seeded parity before comparing measured budgets. Verify the suppression policy reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
