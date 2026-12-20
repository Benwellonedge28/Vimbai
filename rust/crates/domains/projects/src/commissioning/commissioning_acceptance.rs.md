<!-- Commissioning evidence follows reviewed configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative accepted-state evidence for exact reviewed configuration.

# Does not own

This file does not own physical control, safety certification or creating a ledger asset.

# Invariants

Keep installation, reviewed outcomes and qualified commissioning acceptance distinct. A missing required fixture remains NotRun; configuration change requires current review. Failed prerequisites leave acceptance unresolved.

# Integration

~~~text
Configuration edition and review evidence
   ↓
Commissioning evidence follows reviewed configuration
   ↓
Handover and asset intake
~~~

# Scalability

Track per-case completeness and retain former editions.

# Determinism

Pin required-case manifest and exact configuration.

# Resource safety

Synthetic administrative case only; no physical actions.

# Errors

ConfigurationChanged, RequiredCaseNotRun, AcceptanceUnverified.

# Serialization

Configuration/case identities, status and review ref.

# Testing

**Proposed; NotRun.** Configuration 4 reviewed; changed 5 has no review. Installation can be recorded, acceptance stays unresolved.
