# Reports are compared with the merge base

A widget compares a merge request with the report at the merge base, the commit where the branch split off. Only then does it show what this merge request changed. If there is no report for that commit, Ferrix uses the nearest older commit on the target branch, at most 50 back. If there is none either, the widget shows values without a comparison. It always names the commit it compared with.

## Considered Options

- **Latest state of the target branch:** almost always available, but mixes in other people's changes. A test broken on the target branch after the split would look as if this merge request had fixed it.
