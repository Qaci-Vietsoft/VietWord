#!/bin/sh
# Waits for the release build of this tag and starts again the jobs GitHub had no computer
# for, which it cancels after a quarter of an hour. A job that ran and failed, or that a
# person cancelled, is left as it is: sh tools/ci/retry.sh
# Needs GH_TOKEN, GITHUB_REPOSITORY, GITHUB_SHA and GITHUB_REF_NAME, as GitHub Actions sets them.
set -eu
api="repos/$GITHUB_REPOSITORY"
pause="${PAUSE:-60}"

run=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
    run=$(gh api "$api/actions/runs?head_sha=$GITHUB_SHA&event=push&per_page=50" --jq \
        "[.workflow_runs[] | select(.path == \".github/workflows/release.yml\" and .head_branch == \"$GITHUB_REF_NAME\")][0].id // empty")
    [ -n "$run" ] && break
    sleep "$pause"
done
[ -n "$run" ] || { echo "No release build of $GITHUB_REF_NAME."; exit 1; }
echo "Release build: $run"

again=0
while :; do
    sleep "$pause"
    # GitHub not answering once is no reason to give up.
    state=$(gh api "$api/actions/runs/$run" --jq '"\(.status) \(.conclusion)"') || continue
    case "$state" in
        "completed success") echo "Released."; exit 0 ;;
        completed*) ;;
        *) continue ;;
    esac

    jobs=$(gh api "$api/actions/runs/$run/jobs?per_page=100" --jq \
        '.jobs[] | select(.conclusion != "success" and .conclusion != "skipped") | .id') || continue
    [ -n "$jobs" ] || { echo "The build ended as '$state' without a failed job."; exit 1; }
    for job in $jobs; do
        why=$(gh api "$api/check-runs/$job/annotations" --jq '.[].message')
        case "$why" in
            *"was not acquired by Runner"*) echo "No computer for job $job." ;;
            *) echo "Job $job failed by itself: $why"; exit 1 ;;
        esac
    done

    again=$((again + 1))
    [ "$again" -le 10 ] || { echo "Still no computer after 10 tries."; exit 1; }
    echo "Try $again"
    gh api -X POST "$api/actions/runs/$run/rerun-failed-jobs"
done
