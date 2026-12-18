# Encrypted Book container architecture

Design draft, mapped to the Books master at repository baseline `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. This is not a wire specification, supported-format announcement or production authorization.

## Logical framing and authority

The container consists of a minimal public technical envelope, a protected manifest, and independently framed protected content. The manifest describes the Book, consistency/cut, component inventory and schema, the exact scope of authorized content, and completeness evidence. The public envelope is for recognition, compatibility and key-provider dispatch only. Book type, financial/document content, ownership and private manifest fields MUST NOT be exposed before qualified unlocking and disclosure. File extension and external filename are hints, not evidence. Preserve independence between Books in collections: successful access to one Book or its collection index confers no access to another Book.

| Step | Consumer result | Stop condition |
| --- | --- | --- |
| Recognize and bound the input | Technical envelope metadata needed to select supported reader and impose resource limits | Unsupported format/profile, truncated input, impossible lengths and unrecognized required features refuse before allocation or disclosure. |
| Unlock through an approved provider | Private reader capability for this envelope and immutable input identity | Missing key access, unacceptable unlock resource parameters, or unauthenticated security-relevant envelope. No arbitrary profile substitution. |
| Verify protected manifest | Private exact inventory and scope, pinned to the verified capture cut | Missing required component, manifest trust failure or unsupported schema blocks restoration; never interpret missing content as empty authoritative data. |
| Consume and check completeness | Privately staged authorized content bound to the expected container, component and checkpoint; verified completeness verdict | Incomplete, reordered, mismatched or unexpected content remains non-authoritative. Cancellation releases staging and credentials. |
| Hand off | Requested authorized read-only view or an immutable staged candidate for Restoration; not a writable Book | Fresh authoritative access denied or no consistent recoverable cut. Successful decryption never authorizes activation. |

Writer takes a manifest from an owner-verified authorized snapshot; it stages without final path visibility and publishes only after format verification and destination-specific publication proof. If publication outcome is uncertain, preserve artifact identity and resolve against the destination before retry; provider acknowledgement alone does not prove durable custody. Preview exposes no private payload before authenticated scope and a matching disclosure decision.

The master names alternative cryptographic approaches. Don't select a default suite, define new authentication syntax, assign binary fields, or promise interoperability from this architecture. Freeze and independently review the named §54 encoding, profiles, context binding, streaming/chunk integrity, versioning and vectors before production. Required design cases (NotRun): renamed unsupported file, bounded unauthorized input, all-required-content completeness, and one authorized member in a two-member collection without access to the other member.
