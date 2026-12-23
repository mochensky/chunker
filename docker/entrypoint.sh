#!/bin/sh
set -e

# Work as the owner of the server folder: the Minecraft server has to be able to change the new files.
if [ "$(id -u)" = 0 ]; then
    owner=$(stat -c %u:%g /server)
    chown -R "$owner" /data
    exec su-exec "$owner" chunker "$@"
fi
exec chunker "$@"
