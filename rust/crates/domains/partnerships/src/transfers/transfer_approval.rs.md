<!-- Transfer approval versus valuation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking approved authority for a specified proposed transfer edition.

# Does not own

This file does not own issuing grants or considering valuation a transfer.

# Invariants

A new valuation of agreed terms does not qualify a proposed title change. Prior ownership stays unchanged without exact approval.

# Integration

~~~text
Proposal, scoped valuation and partner authority
   ↓
Transfer approval versus valuation
   ↓
Ownership workflow
~~~

# Scalability

Read by stable transfer ID and agreement revision.

# Determinism

Bind original and proposed interests, effective period and exact decision.

# Resource safety

Do not dispatch unrelated refreshes or reveal protected partner records.

# Errors

ApprovalMissing and WrongRevision differ.

# Serialization

Store proposal, valuation and decision refs as separate fields.

# Testing

**Proposed; NotRun.** July 1 valuation with pending transfer preserves prior ownership in June and July.
