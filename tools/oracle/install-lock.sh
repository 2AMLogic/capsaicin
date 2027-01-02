# shellcheck shell=bash
# The install lock of ngspice and osdi. Each sets ORACLE_HOME, and LOCK to a
# lock directory of its own, and defines die and log before calling with_lock.

LOCK_WAIT=1800
# Seconds a lock directory may exist without a pid file before it is treated
# as abandoned (the holder was killed between creating the directory and
# writing its pid).
LOCK_NOPID=3

# with_lock CMD...: run CMD holding the install lock, so concurrent callers
# install once and wait rather than clobber the install. The lock is released
# when CMD returns and, on a failure, on exit.
with_lock() {
  local waited=0 nopid=0 owner
  mkdir -p "$ORACLE_HOME"
  until mkdir "$LOCK" 2>/dev/null; do
    owner=$(cat "$LOCK/pid" 2>/dev/null || true)
    if [[ $owner =~ ^[0-9]+$ ]] && kill -0 "$owner" 2>/dev/null; then
      [ "$waited" -lt "$LOCK_WAIT" ] || die "pid $owner has held $LOCK for ${LOCK_WAIT}s"
      sleep 2; waited=$((waited + 2))
    elif [ -z "$owner" ] && [ "$nopid" -lt "$LOCK_NOPID" ]; then
      sleep 1; nopid=$((nopid + 1))
    else
      log "removing the abandoned lock $LOCK (pid ${owner:-unknown})"
      rm -rf "$LOCK"
    fi
  done
  echo $$ >"$LOCK/pid"
  trap 'rm -rf "$LOCK"' EXIT
  "$@"
  rm -rf "$LOCK"
  trap - EXIT
}
