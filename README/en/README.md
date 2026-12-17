# chunker

A world pre-generator for Minecraft Java Edition written in Rust. Select an area on a live map or use the command line to generate chunks before players explore them.

Only **Minecraft Java Edition 26.3** is currently supported. Support for other versions is planned.

> [!IMPORTANT]
> Stop the server or close the single-player world and make a backup before writing to it.

## Contents

- **Setup**
  - [Features](#features)
  - [Requirements](#requirements)
  - [Installation](#installation)
  - [Quick start](#quick-start)
- **Running chunker**
  - [Command line](#command-line)
  - [Access token](#access-token)
  - [Deploying on a VPS](#deploying-on-a-vps)
- **Reference**
  - [Performance](#performance)
  - [How it works](#how-it-works)
  - [License](#license)
  - [Project structure](#project-structure)

## Features

- **Generation** - [chunker-worldgen](https://github.com/mochensky/chunker-worldgen) generates terrain, structures, features and structure mobs in parallel.

- **Web interface** - a live map of the world (terrain and biomes), the area chosen with the mouse, progress, speed and remaining time. Works the same on a home computer and on a VPS or hosting.
- **Any area** - a square, a circle or a rectangle around any point, in the Overworld, the Nether or the End.
- **Size estimate** - the number of chunks, the disk space and the time before you start; the disk space is measured on sample chunks of the chosen area.
- **Pause and resume** - a task can be paused, resumed and cancelled. It also continues after the program is restarted.
- **Existing chunks** - `generate` skips saved chunks. The web interface lets you change this setting.
- **Terrain only** - save chunks at the `terrain` stage and let the server place structures and features on first load.
- **Data packs** - the world's data packs are taken into account, in the order of `level.dat`.
- **Safe for the world** - chunker locks the world (`session.lock`) like the server does, and refuses to run while the server is running.
- **Single binary** - the web interface is embedded. Game data comes from the vanilla server JAR.
- **Russian and English** - the interface language can be switched.

## Requirements

- A Minecraft 26.3 world: a server folder or a single-player world folder. The world must be created first (start the server once).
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

### Option 2: Build from source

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

To select a folder explicitly, run `chunker --path /path/to/server serve --host 127.0.0.1`. Without `--path`, chunker tries the current folder. If no world opens, use the world picker or browse for a folder.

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
4. Choose what to generate: everything, or terrain only.
5. Check the estimated time and disk usage. Leave **Skip chunks that already exist** enabled to preserve saved chunks, then click **Start generation**.

> [!WARNING]
> Clearing **Skip chunks that already exist** allows chunker to overwrite chunks, including player builds.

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

## Access token

Use `serve --token` or set `CHUNKER_TOKEN` when running `serve` explicitly. Otherwise, with authentication enabled, chunker generates a token and saves it in the cache directory.

- Windows: `%LOCALAPPDATA%\chunker\token`
- Linux and macOS: `~/.cache/chunker/token` (or `$XDG_CACHE_HOME/chunker/token`)

> [!IMPORTANT]
> Keep the printed link private. Anyone with the token can start a job. The default bind address is `0.0.0.0`. Use `serve --host 127.0.0.1` for local access.

## Deploying on a VPS

### Step 1: Upload the binary to the server

```bash
scp chunker-linux-amd64 user@your-server:/opt/minecraft/
ssh user@your-server
chmod +x /opt/minecraft/chunker-linux-amd64
```

### Step 2: Stop the Minecraft server and run chunker

```bash
cd /opt/minecraft
./chunker-linux-amd64 serve --host 127.0.0.1
```

On your own computer, open a second terminal and keep the tunnel running while you use the printed link.

```bash
ssh -N -L 8730:127.0.0.1:8730 user@your-server
```

### Step 3: Keep it running after the SSH session ends (optional)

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

## Performance

### chunker vs. Chunky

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
> Paper 26.3 build 277 stored generation settings per dimension. chunker could not open that layout directly. For these tests only, a copy of the Overworld settings was placed at the vanilla world-level path in disposable copies. chunker skipped the unsupported `paper` data pack.

### Pre-generation with 24 threads

On a Ryzen 9 9900X, chunker generated **1,875 chunks/s** in terrain-only mode and **1,287 chunks/s** in the default mode. Skipping decoration increased median job throughput by **46%**.

| Mode | Median chunks/s | Work left for the server |
|---|---:|---|
| `--terrain-only` | **1,875** | Place structure pieces, ores, trees and other features, then handle lighting and initial mob spawning |
| Default | **1,287** | Handle lighting and initial mob spawning |

These are the final rates reported by `chunker generate` across nine jobs per mode, including region writes. With process startup and shutdown included, the medians were 1,788 and 1,239 chunks/s, respectively.

### Single-thread comparison with Java

On a Ryzen 9 9900X, the Rust terrain benchmark generated **1.52 times as many chunks per second** as the Java oracle. Both ran one generation thread over the same 400 Overworld chunks. The table shows medians across five runs.

| Implementation | Median time per chunk | Chunks/s |
|---|---:|---:|
| chunker-worldgen 0.2.1 (Rust) | **5.17 ms** | **194** |
| Minecraft 26.3 (Java oracle) | 7.85 ms | 127 |

The Java oracle calls the vanilla server classes through reflection and builds temporary neighbor chunks. These numbers include that overhead and exclude structures, decoration, lighting and disk writes. Full server and Chunky throughput can differ.

[Benchmark setup and individual results](https://github.com/mochensky/chunker-worldgen/blob/main/README/en/README.md#performance)

## How it works

- chunker reads `level.dat`, the world generation settings and the data packs of the world, and the game data from the vanilla server jar.
- Chunks are generated region by region, nearest to the center first, on all CPU cores.
- Full generation saves chunks at `features`. The server handles lighting and initial mob spawning. With `--terrain-only`, the saved status is `terrain`.
- Progress is saved in `<world>/.chunker/job.json`, map previews in `<world>/.chunker/preview/`. The folder can be deleted after the generation.

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](../../LICENSE-MIT) and [LICENSE-APACHE](../../LICENSE-APACHE).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.

## Project structure

```
├── crates/
│   └── chunker/
│       ├── src/
│       │   ├── compare.rs   - world comparison
│       │   ├── discover.rs  - world discovery
│       │   ├── main.rs      - command-line interface
│       │   └── web.rs       - web server and API
│       ├── web/
│       │   ├── app.js       - map, job controls and translations
│       │   ├── index.html   - interface markup
│       │   └── style.css    - styles
│       └── Cargo.toml
├── .github/workflows/       - CI and release builds
└── Cargo.toml
```
