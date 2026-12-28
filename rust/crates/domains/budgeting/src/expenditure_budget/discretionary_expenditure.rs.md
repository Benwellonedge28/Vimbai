<!-- Available discretion is read-only; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for available discretion is read-only.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Check scoped released headroom after owner holds/spent; projection neither creates approval nor transfers money.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Available discretion is read-only
   ↓
Authorized Budgeting administrative projection or validation
~~~

# Scalability

Page qualified scoped evidence under fixed cut; report incomplete coverage.

# Determinism

Pin source identities and exact edition, effective or policy revision before deriving output.

# Resource safety

Keep historical records immutable and check current grants; no inferred fiscal or external effect.

# Errors

WrongScope, EvidenceMissing, ReplayConflict or Incomplete as applicable.

# Serialization

Version exact supplied values, scoped references and independent outcome statuses.

# Testing

**Proposed; NotRun.** USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting. Additional scoped invariant fixture C: Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice.
