# chunker

![chunker](../assets/banner_en.png)

A pre-generator of [Minecraft: Java Edition](https://www.minecraft.net) worlds. Runs next to a stopped server, generates chunks identical to vanilla ones, writes them straight into the world and shows the progress on a live map in the browser.

## Contents

- **Getting started**
  - [Features](#features)
  - [Supported versions](#supported-versions)
  - [Requirements](#requirements)
  - [Installation](#installation)
  - [Quick start](#quick-start)
- **Usage**
  - [Command line](#command-line)
  - [Access token](#access-token)
  - [VPS / server (systemd)](#vps--server-systemd)
  - [Docker](#docker)
- **Reference**
  - [Performance](#performance)
  - [How it works](#how-it-works)
- [Project structure](#project-structure)

## Features

![Live map while an area is being generated](../assets/map-en.png)

**Generation**

- **Finished chunks** - [chunker-worldgen](https://github.com/mochensky/chunker-worldgen) generates terrain, structures, features and structure mobs in parallel.
- **Structures** - generate all structures, none or only the ones you choose, for example villages and strongholds.
- **Terrain only** - save chunks at the `terrain` stage and let the server place structures and features on first load.
- **Existing chunks** - `generate` skips saved chunks. The web interface lets you change this setting.
- **Data packs** - the world's data packs are taken into account, in the order of `level.dat`.

**Web interface**

- **Live map** - the world as it is generated (terrain and biomes), the area chosen with the mouse, progress, speed and remaining time. Works the same on a home computer and on a VPS or hosting.
- **Any area** - a square, a circle or a rectangle around any point, in the Overworld, the Nether or the End.
- **Size estimate** - the number of chunks, the disk space and the time before you start; the disk space is measured on sample chunks of the chosen area.
- **Pause and resume** - a task can be paused, resumed and cancelled. It also continues after the program is restarted.
- **Russian and English** - the interface language can be switched.

**Servers**

- **Vanilla and Paper** - opens worlds of both, with the structure seeds of `spigot.yml`, the generation settings of Paper and the worlds created by plugins.
- **Safe for the world** - chunker locks the world (`session.lock`) like the server does, and refuses to run while the server is running.
- **Single binary** - the web interface is embedded. Game data comes from the vanilla server JAR.

> [!IMPORTANT]
> Stop the server or close the single-player world and make a backup before writing to it.

## Supported versions

| Minecraft Java Edition | Since chunker |
|---|---|
| 26.4.1 | 1.0.0 |
| 26.4 | 1.0.0 |
| 26.3 | 0.1.0 |

## Requirements

- A world of a [supported version](#supported-versions): a server folder or a single-player world folder. The world must be created first (start the server once).
- A world of the vanilla server or of Paper (checked with Paper 26.3; servers based on it, such as Purpur, use the same files). Structure seeds from `spigot.yml`, `feature-seeds` and `generate-flat-bedrock` from the Paper settings are taken into account.
- A world created by a plugin (Multiverse and others) needs at least one generated chunk: chunker tells by it whether the world is an Overworld, a Nether or an End. Worlds with a custom generator of a plugin are not supported, chunker would fill them with vanilla terrain.
- The server must be stopped while chunker generates.
- Internet access if the server JAR is missing and needs to be downloaded from Mojang.
- Rust 1.90+ (only when building from source; not needed for the pre-built binaries).

## Installation

### Option 1: Download a pre-built binary (recommended)

Go to the [releases page](https://github.com/mochensky/chunker/releases/latest) and download the binary for your OS:

- `chunker-windows-amd64.exe` - Windows
- `chunker-linux-amd64` - Linux (x86-64)
- `chunker-linux-arm64` - Linux (ARM64)
- `chunker-macos-arm64` - macOS (Apple Silicon)

The Linux builds use musl. Choose the binary that matches your CPU architecture.

### Option 2: Docker

The image `ghcr.io/mochensky/chunker`, see [Docker](#docker).

### Option 3: Build from source

```bash
git clone https://github.com/mochensky/chunker
cd chunker
cargo build --release --locked
```

The binary is `target/release/chunker` (`chunker.exe` on Windows).

## Quick start

### Step 1: Stop the server

chunker writes the region files of the world directly, so the server must not run at the same time. If the server is running, chunker shows it and does not start the generation.

### Step 2: Run chunker in the server folder

Put the binary into the server folder (where `server.properties` is) or into a world folder (where `level.dat` is) and run it.

**Linux (x86-64)**

```bash
chmod +x chunker-linux-amd64
./chunker-linux-amd64 serve --host 127.0.0.1
```

**Windows (x86-64)**

```cmd
cd C:\path\to\server
chunker-windows-amd64.exe serve --host 127.0.0.1
```

**macOS (Apple Silicon)**

```bash
chmod +x chunker-macos-arm64
./chunker-macos-arm64 serve --host 127.0.0.1
```

To select a folder explicitly, run `chunker --path /path/to/server serve --host 127.0.0.1`. Without `--path`, chunker tries the current folder. If no world opens, choose one of the worlds found on the machine or browse for a folder.

![Choosing a world](../assets/picker-en.png)

Example output

```
INFO chunker::web: web UI: http://127.0.0.1:8730/?token=3f9c1a...
```

### Step 3: Open the web interface

Open the printed URL on the same computer. The browser stores the token in a cookie. For a remote machine, use the SSH tunnel described below.

### Step 4: Choose the area and start

1. Choose the dimension.
2. Click the map to place the center, or type the coordinates.
3. Set the radius, or choose a preset. Drag the outline on the map to resize it. Shift + drag draws a rectangle.
4. Choose the contents: everything, or terrain only. Below, choose which structures to generate.
5. Check the estimated time and disk usage. Leave **Keep chunks that already exist** enabled (under **More settings**), then click **Start generation**.

> [!WARNING]
> Structures you leave out never appear in the generated chunks, the server does not add them later. Clearing **Keep chunks that already exist** allows chunker to overwrite chunks, including player builds.

![Choosing an area and structures](../assets/area-en.png)

The **Biomes** layer shows the biomes on screen with a legend.

![Biome layer of the map](../assets/biomes-en.png)

The interface also works on a phone.

<img src="../assets/phone-en.png" alt="chunker on a phone" width="320">

## Command line

These examples assume `chunker` is on your `PATH`. If you downloaded a release, substitute the path to your binary, for example `./chunker-linux-amd64`.

```bash
# A square of 2048x2048 blocks around 0,0 in the Overworld
chunker --path /path/to/server generate --radius 1024

# A circle in the Nether around a point
chunker --path /path/to/server generate --dimension minecraft:the_nether --center 500,-200 --radius 512 --shape circle

# A rectangle: 1024 blocks to each side along X, 256 along Z
chunker --path /path/to/server generate --shape rectangle --radius 1024 --radius-z 256

# Terrain only
chunker --path /path/to/server generate --radius 1024 --terrain-only

# Only villages and strongholds
chunker --path /path/to/server generate --radius 1024 --structures villages,strongholds

# Information about the world
chunker --path /path/to/server info
```

In the web interface an unfinished task is continued with the **Resume** button, also after a restart. On the command line, run the same `generate` again: chunks that are already saved are skipped.

For diagnostics, see `chunker compare --help` and `chunker dump-chunk --help`.

### Options

| Option | Description |
|---|---|
| `-p, --path <folder>` | server folder or world folder (default: the current folder) |
| `--server-jar <file>` | the server jar to read the game data from (vanilla, bundler or Paper's `cache/mojang_*.jar`) |
| `--cache-dir <folder>` | where the downloaded server jar and the access token are kept |
| `--offline` | never download the server jar |

`serve` (the web interface):

| Option | Description |
|---|---|
| `--host <address>` | address to listen on (default `0.0.0.0`; `127.0.0.1` allows local access only) |
| `--port <port>` | port (default `8730`) |
| `--token <token>` | access token (also the `CHUNKER_TOKEN` variable); random if not set |
| `--no-auth` | no token; only for a trusted network |

`generate`:

| Option | Description |
|---|---|
| `--dimension <id>` | `minecraft:overworld` (default), `minecraft:the_nether`, `minecraft:the_end` |
| `--center <X,Z>` | center in blocks (default `0,0`) |
| `--radius <blocks>` | radius in blocks; along X for a rectangle |
| `--radius-z <blocks>` | radius along Z of a rectangle (defaults to `--radius`) |
| `--shape <shape>` | `square` (default), `circle` or `rectangle` |
| `--threads <n>` | worker threads, `0` for all CPUs (default) |
| `--terrain-only` | only terrain; the server places structures and features later |
| `--structures <list>` | `all` (default), `none`, or ids of structure sets or structures separated by commas: `villages,strongholds` |

## Access token

Use `serve --token` or set `CHUNKER_TOKEN` when running `serve` explicitly. Otherwise, with authentication enabled, chunker generates a token and saves it in the cache directory.

- Windows: `%LOCALAPPDATA%\chunker\token`
- Linux and macOS: `~/.cache/chunker/token` (or `$XDG_CACHE_HOME/chunker/token`)

> [!IMPORTANT]
> Keep the printed link private. Anyone with the token can start a job. The default bind address is `0.0.0.0`. Use `serve --host 127.0.0.1` for local access.

## VPS / server (systemd)

### 1. Upload the binary to the server

```bash
scp chunker-linux-amd64 user@your-server:/opt/minecraft/
ssh user@your-server
chmod +x /opt/minecraft/chunker-linux-amd64
```

### 2. Stop the Minecraft server and run chunker

```bash
cd /opt/minecraft
./chunker-linux-amd64
```

chunker prints a link with the address of the server. Open it on any device, a phone too:

```
INFO chunker::web: from other devices: http://203.0.113.10:8730/?token=3f9c1a...
```

If the page does not open, allow TCP port 8730 in the firewall of the server and in the control panel of the hosting. `serve --port` sets another port.

> [!WARNING]
> The connection by IP address is not encrypted, and anyone with the link can overwrite chunks of the world. Stop chunker when the generation is done, or use the SSH tunnel below.

#### Through an SSH tunnel

The page is then reachable only through SSH. Run on the server:

```bash
./chunker-linux-amd64 serve --host 127.0.0.1
```

On your own computer, open a second terminal and keep the tunnel running while you use the printed link.

```bash
ssh -N -L 8730:127.0.0.1:8730 user@your-server
```

### 3. Keep it running after the SSH session ends (optional)

To use systemd, stop the foreground instance first. The example assumes a `minecraft` user with write access to the world. Save it as `/etc/systemd/system/chunker.service`.

```ini
[Unit]
Description=chunker
After=network.target

[Service]
Type=simple
User=minecraft
WorkingDirectory=/opt/minecraft
ExecStart=/opt/minecraft/chunker-linux-amd64 --path /opt/minecraft serve --host 127.0.0.1
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl start chunker
sudo journalctl -u chunker -f
```

Stop it with `sudo systemctl stop chunker` before you start the Minecraft server.

## Docker

A ready-made image is published to `ghcr.io/mochensky/chunker` with every release (for `amd64` and `arm64`). It is the same program as in the releases. Useful if your Minecraft server runs in Docker too, for example in Pterodactyl or `itzg/minecraft-server`.

### 1. Download `docker-compose.yml`

```bash
mkdir chunker && cd chunker
curl -O https://raw.githubusercontent.com/mochensky/chunker/main/docker-compose.yml
```

### 2. Set the server folder

```yaml
services:
  chunker:
    image: ghcr.io/mochensky/chunker:latest
    container_name: chunker
    ports:
      - "8730:8730"
    volumes:
      - /opt/minecraft:/server
      - ./data:/data
```

Replace `/opt/minecraft` with your server folder, the one with `server.properties`. The access token and the downloaded server jar are stored in `data/` next to `docker-compose.yml`.

chunker works as the owner of the server folder, so the server can change the new chunks.

### 3. Stop the Minecraft server and start chunker

```bash
docker compose up -d
docker compose logs
```

Open the link from the log and put the IP address of your server into it:

```
INFO chunker::web: from other devices: http://<IP of this server>:8730/?token=3f9c1a...
```

> [!WARNING]
> Docker opens the port past the `ufw` firewall. To allow access only through an SSH tunnel, write `"127.0.0.1:8730:8730"` in `ports`.

### Commands

```bash
# Generate from the command line, without the web interface
docker compose run --rm chunker generate --radius 1024

# Stop, before you start the Minecraft server
docker compose down

# Update to the latest version
docker compose pull
```

### Building the image from source

On Linux x86-64, with the musl toolchain (`musl-tools` on Debian and Ubuntu):

```bash
rustup target add x86_64-unknown-linux-musl
CC_x86_64_unknown_linux_musl=musl-gcc cargo build --release --locked --target x86_64-unknown-linux-musl
mkdir -p build
cp target/x86_64-unknown-linux-musl/release/chunker build/chunker-linux-amd64
docker build -t chunker .
```

Then replace `image: ghcr.io/mochensky/chunker:latest` with `image: chunker` in `docker-compose.yml`.

## Performance

### chunker vs. Chunky

Measured on Minecraft 26.3 with chunker 0.1. Version 1.0.0 has not been measured this way yet.

On the same 4,225 Overworld chunks with 24 workers, **chunker cut the time spent generating on a running server by 42%**, from 6.99 s to 4.08 s. Including the offline step, the total time to `full` fell from 6.99 s to 6.81 s.

| Metric | [Chunky on Paper](https://modrinth.com/plugin/chunky/version/IGu4woND) | chunker | chunker `--terrain-only` |
|---|---:|---:|---:|
| Status after the first pass | `full` | `features` | `terrain` |
| First pass | 6.99 s | **2.73 s** | **2.04 s** |
| Chunks/s in the first pass | 605 | **1,545** | **2,073** |
| First-pass throughput vs. Chunky | 1.00× | **2.56×** | **3.43×** |
| Time on the running server | 6.99 s | **4.08 s** | 5.12 s |
| Total time to `full` | 6.99 s | **6.81 s** | 7.14 s |
| Chunks/s to `full` | 605 | **620** | 592 |

**The first pass covers different work.** Chunky runs inside Paper and produces fully generated chunks. Both chunker modes run offline. Paper still handles lighting and initial mob spawning, plus decoration in terrain-only mode. We ran Chunky on Paper to finish both sets of pre-generated chunks and verified every target chunk reached `full`.

Medians of three runs per workflow on a Ryzen 9 9900X. Each total is the median of the paired times. Server time includes `save-all flush` and excludes startup and shutdown. With Paper's default six workers on this machine, Chunky alone took 8.54 s (494 chunks/s). Paper also handles game ticks and loaded chunks during generation. We did not measure that overhead separately.

The 0.18 s difference to `full` is too small to establish a consistent overall lead from three runs on one area.

> [!IMPORTANT]
> Paper 26.3 build 277 stores generation settings per dimension. chunker 0.1 could not open that layout, 1.0.0 can. For these tests only, a copy of the Overworld settings was placed at the vanilla world-level path in disposable copies. chunker skipped the unsupported `paper` data pack.

### Pre-generation with 24 threads

| Minecraft | Default, chunks/s | `--terrain-only`, chunks/s |
|---|---:|---:|
| 26.4.1 | **1,512** | **2,068** |
| 26.3 | **1,485** | **2,020** |

Default jobs leave lighting and initial mob spawning to the server. With `--terrain-only` it also places structure pieces, ores, trees and other features.

Medians of nine runs of the library behind chunker (chunker-worldgen 0.3.0) on a Ryzen 9 9900X, over three areas of 4,096 Overworld chunks. The time includes writing the region files. Opening the world is excluded.

### Single-thread comparison with Java

| Minecraft | chunker-worldgen 0.3.0 | Java oracle | Speedup |
|---|---:|---:|---:|
| 26.4 | **235 chunks/s** | 147 chunks/s | **1.60×** |
| 26.3 | **199 chunks/s** | 127 chunks/s | **1.57×** |

Terrain of the same 400 Overworld chunks. The Java oracle calls the vanilla server classes through reflection and builds temporary neighbor chunks. These numbers include that overhead and exclude structures, decoration, lighting and disk writes. Full server and Chunky throughput can differ.

[Benchmark setup and individual results](https://github.com/mochensky/chunker-worldgen/blob/main/README/en/README.md#performance)

## How it works

- chunker reads `level.dat`, the world generation settings and the data packs of the world, and the game data from the vanilla server jar.
- Chunks are generated region by region, nearest to the center first, on all CPU cores.
- Full generation saves chunks at `features`. The server handles lighting and initial mob spawning. With `--terrain-only`, the saved status is `terrain`.
- Progress is saved in `<world>/.chunker/job.json`, the chosen structures in `<world>/.chunker/structures.json`, map previews in `<world>/.chunker/preview/`. The folder can be deleted after the generation.

## Project structure

```
├── crates/
│   └── chunker/
│       ├── src/
│       │   ├── compare.rs   - world comparison
│       │   ├── discover.rs  - world discovery
│       │   ├── main.rs      - command-line interface
│       │   ├── structures.rs - choice of structures
│       │   └── web.rs       - web server and API
│       ├── web/
│       │   ├── app.js       - map, job controls and translations
│       │   ├── index.html   - interface markup
│       │   └── style.css    - styles
│       └── Cargo.toml
├── docker/entrypoint.sh     - start of the container
├── README/assets/           - screenshots
├── .github/workflows/       - CI and release builds
├── Dockerfile
├── docker-compose.yml
└── Cargo.toml
```
