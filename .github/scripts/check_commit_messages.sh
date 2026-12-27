#!/usr/bin/env bash
# Checks that the subject of every commit in the given range starts with a conventional commit
# type, e.g. `feat: …`, `fix(use_websocket): …` or `feat!: …`.
# release-plz only releases a crate when one of its commits is a `feat`, `fix`, `perf`, `revert` or
# breaking (`!`) commit (see `release_commits` in `release-plz.toml`), so commits without a type
# would never be released.
#
# Usage: check_commit_messages.sh <revision range> [<more subjects to check>…]
# Example: .github/scripts/check_commit_messages.sh origin/main..HEAD

set -euo pipefail

range="$1"
shift

pattern='^((feat|fix|perf|docs|refactor|test|chore|ci|build|style|revert)(\([^)]+\))?!?: .+|Merge .+|Revert ".+)$'

# Not in a process substitution below, as that would hide a failure, e.g. of an unknown revision.
log="$(git log --format=%s "$range")"

subjects=()
while IFS= read -r subject; do
    if [ -n "$subject" ]; then
        subjects+=("$subject")
    fi
done <<< "$log"
subjects+=("$@")

failed=0
for subject in ${subjects[@]+"${subjects[@]}"}; do
    if ! [[ "$subject" =~ $pattern ]]; then
        echo "::error::Doesn't start with a conventional commit type: $subject"
        failed=1
    fi
done

if [ "$failed" -ne 0 ]; then
    echo
    echo "Start the message with one of feat, fix, perf, docs, refactor, test, chore, ci, build,"
    echo "style or revert, optionally followed by a scope in parentheses and a \`!\` for breaking"
    echo "changes, then \`: \`. Only feat, fix, perf, revert and breaking commits lead to a release."
    echo "See https://www.conventionalcommits.org"
    exit 1
fi

echo "All ${#subjects[@]} commit messages start with a conventional commit type."
