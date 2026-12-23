#!/bin/bash
# Checks the image on a small world: a running server is noticed, chunks get the owner of the server
# folder, the web interface answers. Needs Docker, Python 3 and sudo.
set -euo pipefail

image=$1
dir=$(mktemp -d)
mkdir -p "$dir/server" "$dir/data"
cp -r "$(dirname "$0")/test-world" "$dir/server/world"
echo "level-name=world" > "$dir/server/server.properties"
touch "$dir/server/world/session.lock"
sudo chown -R 1234:1234 "$dir/server"
run=(docker run --rm -v "$dir/server:/server" -v "$dir/data:/data")

# Java's FileChannel.tryLock is an fcntl lock, like lockf here.
sudo python3 -c '
import fcntl, os, sys, time
f = open(sys.argv[1], "r+")
fcntl.lockf(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
open(sys.argv[2], "w").close()
while not os.path.exists(sys.argv[3]):
    time.sleep(0.2)
' "$dir/server/world/session.lock" "$dir/locked" "$dir/stop" &
until [ -e "$dir/locked" ]; do sleep 0.2; done
if "${run[@]}" "$image" generate --radius 64 > "$dir/log" 2>&1; then
    cat "$dir/log"
    echo "chunker did not notice the running server"
    exit 1
fi
cat "$dir/log"
grep -q "the world is in use" "$dir/log"
touch "$dir/stop"
wait

"${run[@]}" "$image" generate --radius 64
region="$dir/server/world/dimensions/minecraft/overworld/region/r.0.0.mca"
test "$(stat -c %u:%g "$region")" = 1234:1234

id=$("${run[@]}" -d -p 8730:8730 "$image" serve --token test)
sleep 3
docker logs "$id"
curl -fsS "http://localhost:8730/api/world?token=test" | grep -q 12345
docker stop "$id"
echo "the image works"
