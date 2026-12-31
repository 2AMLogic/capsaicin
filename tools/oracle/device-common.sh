# shellcheck shell=bash
# psp-device and mom-device set COMMAND, ROOT and PIN_FILE before sourcing
# this file, and WORK, CRATE and KEEP before installing the cleanup trap.

log() { printf '%s: %s\n' "${COMMAND##*/}" "$*" >&2; }
die() { log "$@"; exit 1; }
usage() {
  awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"
}

# lock_value KEY: the value of the KEY= line of the pin file.
lock_value() {
  local v
  v=$(sed -n "s/^$1=//p" "$PIN_FILE") || die "cannot read $PIN_FILE"
  v=${v%%$'\n'*}
  [ -n "$v" ] || die "$PIN_FILE has no $1= line"
  printf '%s\n' "$v"
}

# outside_repository DIR: DIR as an absolute path with its links resolved,
# refused when it is the repository or lies inside it. Nothing is created:
# the part of DIR that exists is resolved and the rest appended.
outside_repository() {
  local at=$1 rest='' real
  case $at in /*) ;; *) at=$PWD/$at ;; esac
  while [ ! -d "$at" ]; do
    case ${at##*/} in
      ..) die "$1 goes up from a directory that does not exist" ;;
    esac
    rest=/${at##*/}$rest
    at=$(dirname "$at")
  done
  real=$(cd "$at" && pwd -P)
  real=${real%/}$rest
  case $real/ in
    "$ROOT"/*) die "$1 is inside the repository: set CAPSAICIN_ORACLE_HOME outside it" ;;
  esac
  printf '%s\n' "$real"
}

# shellcheck disable=SC2317 # run by the trap
cleanup() {
  rm -rf "${WORK:?}"
  if [ -n "$CRATE" ] && [ "$KEEP" != 1 ]; then rm -rf "${CRATE:?}"; fi
}
