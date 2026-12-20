#!/usr/bin/env bash

set -euo pipefail

PREFIX="$(readlink -f ../cross)"
export PREFIX
export TARGET=i686-elf
export PATH="$PREFIX/bin:$PATH"

usage() {
  cat <<'EOF'
Usage: ./build.sh ACTION...

Actions can be written as words or combined shortcuts:
  c, clean      Remove generated files
  b, build      Build the disk image
  r, run        Build if needed, then start QEMU
  d, run-debug  Build if needed, then start QEMU with -S

Examples:
  ./build.sh cb       Clean, then build
  ./build.sh c b r    Clean, build, then run
  ./build.sh build run
EOF
}

if (($# == 0)); then
  usage
  exit 2
fi

for arg in "$@"; do
  case "$arg" in
  clean | build | run)
    actions=("$arg")
    ;;
  [cbrd]*)
    actions=()
    for ((i = 0; i < ${#arg}; i++)); do
      action="${arg:i:1}"
      case "$action" in
      c) actions+=(clean) ;;
      b) actions+=(build) ;;
      r) actions+=(run) ;;
      d) actions+=(run-debug) ;;
      *)
        echo "Unknown action: $action" >&2
        usage >&2; exit 2
        ;;
      esac
    done
    ;;
  *)
    echo "Unknown action: $arg" >&2
    usage >&2
    exit 2
    ;;
  esac

  for action in "${actions[@]}"; do
    case "$action" in
    clean) make clean ;;
    build) make build ;;
    run) make run ;;
    run-debug) make run-debug ;;
    esac
  done
done
