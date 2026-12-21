<!-- Trade-finance settlement evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns binding independent matched payment observation to an existing financing arrangement.

# Does not own

This file does not own moving funds, settlement execution or posting.

# Invariants

A legacy paid label cannot qualify settlement. A provider receipt must correlate to the same scope, instrument and obligation.

# Integration

~~~text
Financing record and Banking receipt
   ↓
Trade-finance settlement evidence
   ↓
Finance advisory view
~~~

# Scalability

Look up exact scoped obligation rather than amount search.

# Determinism

Pin receipt, arrangement revision and normalized state.

# Resource safety

Do not trigger writes or publish payment credentials.

# Errors

ReceiptMissing, ReferenceMismatch and LegacyOnly differ.

# Serialization

Store original legacy label and separate typed qualification result.

# Testing

**Proposed; NotRun.** Paid label without matching Banking receipt stays unverified; owner balance unchanged.
