#!/usr/bin/env bash
# Opens a PR that moves the mimalloc submodule to release TAG (commit SHA), and
# starts CI on it. Does nothing while an update PR is open, so that each
# release starts CI once.
#
# Usage: open-mimalloc-update-pr.sh BODY_FILE
# Run it in a checkout of BASE, with GH_TOKEN, TAG, SHA, BASE, SUBMODULE and
# BRANCH set.
set -euo pipefail
[[ $TAG =~ ^v3\.[0-9]+\.[0-9]+$ ]] || { echo "unexpected tag: $TAG" >&2; exit 1; }
[[ $SHA =~ ^[0-9a-f]{40}$ ]] || { echo "unexpected sha: $SHA" >&2; exit 1; }

open=$(gh pr list --head "$BRANCH" --state open --json number --jq '.[0].number // empty')
if [ -n "$open" ]; then
  echo "update PR #$open is open; nothing to do"
  exit 0
fi

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git update-index --cacheinfo "160000,$SHA,$SUBMODULE"
git commit -m "Update mimalloc to $TAG"
gh auth setup-git
git push --force origin "HEAD:refs/heads/$BRANCH"
gh pr create --base "$BASE" --head "$BRANCH" --title "Update mimalloc to $TAG" --body-file "$1"

# A PR opened with GITHUB_TOKEN does not trigger CI by itself.
gh workflow run ci.yml --ref "$BRANCH"
