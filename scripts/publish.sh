#!/bin/sh
set -eu
# Uploads become live on itch.io. Run only with explicit authorization.
if [ "${MYCELIUM_PUBLISH_AUTHORIZED:-}" != yes ]; then
  echo "Set MYCELIUM_PUBLISH_AUTHORIZED=yes to authorize publishing." >&2
  exit 1
fi
: "${1:?Usage: publish.sh DIRECTORY USER/GAME:CHANNEL}"
: "${2:?Usage: publish.sh DIRECTORY USER/GAME:CHANNEL}"
command -v butler >/dev/null
exec butler push "$1" "$2"
