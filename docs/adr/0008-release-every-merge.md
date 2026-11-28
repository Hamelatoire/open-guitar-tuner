---
status: accepted (built)
---

# A release for every merge to main

So that the latest work can always be downloaded, CI publishes a GitHub release for every merge to `main`, with the plugins for each platform attached as zip files. The version is one patch above the newest `v*` tag, and pushing a tag such as `v0.2.0` releases that version as is. CI stamps the version into the crates before building, so the plugins report the same version as their release.

## Consequences

- Every merge publishes a release, even one that only changes documentation.
- Merges to `main` run one at a time, so two releases can't take the same version.
