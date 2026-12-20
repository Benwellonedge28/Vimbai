<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `bank_transaction_code.rs`, `classification_evidence.rs`, `classification_profile.rs`, `classification_registry.rs`, `classification_result.rs`, `classification_rule.rs`, `counterparty_classification.rs`, `merchant_category_reference.rs`, `transaction_channel.rs`, `transaction_classification.rs`, `transaction_purpose.rs`. The pinned owner design declares `src/classification/mod.rs` at line 1309.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `bank_transaction_code.rs`, `classification_evidence.rs`, `classification_profile.rs`, `classification_registry.rs`, `classification_result.rs`, `classification_rule.rs`, `counterparty_classification.rs`, `merchant_category_reference.rs`, `transaction_channel.rs`, `transaction_classification.rs`, `transaction_purpose.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `bank_transaction_code.rs`, `classification_evidence.rs`, `classification_profile.rs`, `classification_registry.rs`, `classification_result.rs`, `classification_rule.rs`, `counterparty_classification.rs`, `merchant_category_reference.rs`, `transaction_channel.rs`, `transaction_classification.rs`, `transaction_purpose.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized bank-source snapshots and reviewed imports
   ↓
Src Classification module boundary
   ↓
versioned external observation intake
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. In a synthetic composition fixture, import each previously qualified child (`bank_transaction_code.rs`, `classification_evidence.rs`, `classification_profile.rs`, `classification_registry.rs`, `classification_result.rs`, `classification_rule.rs`, `counterparty_classification.rs`, `merchant_category_reference.rs`, `transaction_channel.rs`, `transaction_classification.rs`, `transaction_purpose.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
