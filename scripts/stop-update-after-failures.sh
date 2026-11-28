#!/usr/bin/env bash
# Runs when a run of the mimalloc update workflow fails. Disables the workflow
# if the two runs before this one failed as well.
set -euo pipefail
workflow=update-mimalloc.yml

earlier_failed=$(gh run list --workflow "$workflow" --status completed --limit 2 \
  --json conclusion --jq 'length == 2 and all(.[]; .conclusion == "failure")')
if [ "$earlier_failed" != true ]; then
  exit 0
fi

echo "::error::$workflow failed 3 times in a row, so it disables itself. Fix the cause, then enable it again."
gh workflow disable "$workflow"
