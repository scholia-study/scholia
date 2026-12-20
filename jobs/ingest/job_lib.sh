# Shared by this image's entrypoints (texts and links). Source this; don't
# execute it.

# Tee all further output to a report; on exit upload it to the auto-ingest
# bucket and, on success, push the summary to ntfy. The caller defines
# `job_summary <report>`.
job_report() {
    JOB_NAME="$1"
    JOB_VERSION="$2"
    JOB_REPORT="$(mktemp)"
    exec > >(tee "$JOB_REPORT") 2>&1
    trap job_notify EXIT
}

job_notify() {
    local status=$?
    sleep 1 # let tee drain
    local ts outcome summary
    ts="$(date -u +%Y%m%dT%H%M%SZ)"
    outcome=$([ "$status" -eq 0 ] && echo ok || echo failed)
    rclone copyto "$JOB_REPORT" \
        "scholia:scholia-assets-auto/${JOB_NAME}/reports/${ts}-${JOB_VERSION}-${outcome}.log" \
        2>/dev/null || true
    if [ "$status" -eq 0 ] && [ -n "${NTFY_URL:-}" ]; then
        summary="$(job_summary "$JOB_REPORT" || true)"
        curl -fsS -o /dev/null -m 10 \
            -H "Title: ingest ${JOB_NAME}" \
            -H "Priority: low" \
            -H "Tags: package" \
            -d "${JOB_NAME}@${JOB_VERSION}: ${summary:-done}" \
            "$NTFY_URL" || true
    fi
}

# CI ends every upload with a `.complete` marker. Freshly created prefixes can
# lag in Hetzner's S3 listings (seen in the wild: a Job listed an empty prefix
# minutes after a verified upload), so poll rather than trusting the first
# answer.
wait_for_artifact() {
    local src="$1" attempt
    for attempt in 1 2 3 4 5 6; do
        if rclone lsf "$src" --max-depth 1 | grep -qxF ".complete"; then
            return 0
        fi
        echo "waiting for ${src} to appear in listings (attempt ${attempt}/6)..."
        sleep 10
    done
    echo "error: ${src} has no .complete marker after 6 checks." >&2
    echo "Either the artifact hit the auto-ingest bucket's 30-day expiry, or its" >&2
    echo "upload never finished. Re-run the Build workflow (workflow_dispatch)" >&2
    echo "to rebuild + re-upload; it re-copies and re-marks incomplete prefixes." >&2
    return 1
}
