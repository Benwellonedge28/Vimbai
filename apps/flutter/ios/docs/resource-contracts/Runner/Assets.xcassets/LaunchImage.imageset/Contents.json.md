# Ownership

This file owns the Xcode iOS launch image asset catalogue manifest, binding declared idiom/size/scale slots to the existing image files.

Pinned source: [apps/flutter/ios/Runner/Assets.xcassets/LaunchImage.imageset/Contents.json](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/Runner/Assets.xcassets/LaunchImage.imageset/Contents.json); SHA-256 `ccc7950fd5f5b82067c85f667940a9d59189151460761ece8098ca78daa19469`. This is a documentary contract, not an executable change.

# Does not own

This file does not own image artistic content, application identity authorization, runtime rendering, platform signing or release acceptance.

# Invariants

- Current manifest has 3 image slots and info version 1/author xcode. Preserve slot identity and exact case-sensitive filenames; repeated filename across compatible slots is intentional when declared.
- The three universal slots use 1x, 2x and 3x LaunchImage filenames referenced by the launch storyboard.
- Validate referenced bytes and dimensions against declared slots; no auto-substitution with a different icon.
- The documentary companion remains in the owning platform resource-contract tree, not inside an asset catalogue or compiler resource directory.

# Integration

```text
packaging source images and selected Xcode platform
   ↓
iOS launch image Contents.json slot mapping
   ↓
Xcode asset compiler and native resource consumer
```

Existing owner contracts: [apps/flutter/ios/IOS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/IOS-DESIGN.md).

# Scalability

No semantic limit is imposed on eligible platform image variants. The current slot inventory is a versioned profile, not a universal semantic limit.

# Determinism

Pin manifest bytes, image digests, dimensions and asset compiler edition; canonical comparison orders slot tuples by idiom/size/scale.

# Resource safety

Resolve only paths inside the asset set; reject path escapes and unreviewed image substitutions; bounded decoding and no customer-derived imagery.

# Errors

Malformed JSON, duplicate conflicting slot, missing image, invalid dimension/scale and unsupported SDK slot are distinct.

# Serialization

Preserve info metadata and declared images objects; record slot tuple, referenced filename, digest and validation disposition; do not duplicate image bytes.

# Testing

Proposed acceptance (NotRun): Remove synthetic 2x asset from a copy while retaining the declared slot; report missing variant, not successful full launch-resource coverage.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
