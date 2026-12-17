# The git binary for protocol and writes, gix for reads

The `git` binary serves fetch and push, merges and maintains repositories. gix reads trees, commits, blobs and diffs inside the process. Everything sits behind `ferrix-git`, so operations can move to gix or to a separate storage service later.

As of December 2026 only the `git` binary can serve fetch and push:

- gitoxide lists server-side upload-pack and receive-pack as [not implemented](https://github.com/GitoxideLabs/gitoxide/blob/main/crate-status.md), and closed two pull requests for upload-pack ([#2465](https://github.com/GitoxideLabs/gitoxide/pull/2465), [#2887](https://github.com/GitoxideLabs/gitoxide/pull/2887)) without merging them.
- libgit2 describes itself as [purely a consumer of Git](https://github.com/libgit2/libgit2#readme) and offers no server side.

## Considered Options

- **`git` binary only:** one implementation, but a process and text parsing for every page view.
- **Own protocol implementation on gix:** months of work in which bugs damage repositories.

## Consequences

`git` is a runtime dependency. gix is below 1.0 and releases often; its types stay inside `ferrix-git`. In a small test, gix 0.91 read a packed SHA-256 repository correctly, although its status page lists SHA-256 support as incomplete.
