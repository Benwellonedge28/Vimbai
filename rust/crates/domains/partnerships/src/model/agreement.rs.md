<!-- Keep restated terms as separate agreement edition; planned design only, no implementation claimed. -->

# Ownership

This file owns keep restated terms as separate agreement edition for AgreementId, Edition and approval status.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Valuation input does not adopt proposed ownership changes

# Integration

~~~text
Scoped AgreementId, Edition and approval status
   ↓
Keep restated terms as separate agreement edition
   ↓
Authorized agreement view
~~~

# Scalability

Index scoped agreement and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior agreement unchanged.

# Serialization

Versioned scope, AgreementId, Edition and approval status, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** July valuation alone leaves old ownership effective.
