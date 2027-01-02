<!-- Historical tier continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns historical tier continuity at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Legacy Business and Nonprofit remain distinct from six launch profiles.

# Integration

~~~text
Versioned books owner evidence
   ↓
Historical tier continuity
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant legacy tiers evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and historical tier continuity evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteLegacyTiersEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Legacy Business and Nonprofit remain distinct from six launch profiles. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `legacy_tiers.rs`. Tested by `business_and_nonprofit_stay_tiers_and_odd_values_round_trip`.
