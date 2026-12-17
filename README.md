# chunker

Pre-generate Minecraft worlds before players explore them. Choose an area on a live map or run a job from the command line. chunker writes the chunks directly to the world folder while the server is stopped.

Currently supports **Minecraft Java Edition 26.3** only. Support for other versions is planned.

[Download](https://github.com/mochensky/chunker/releases/latest) · [Quick start](#quick-start) · [Features](#features) · [Benchmarks](#benchmarks) · [Documentation](#documentation)

## Quick start

> [!IMPORTANT]
> Stop the server or close the single-player world and make a backup first. Paper 26.3 build 277 uses a world layout that chunker cannot open directly.

1. [Download chunker](https://github.com/mochensky/chunker/releases/latest) for your platform.
2. Place the binary next to `server.properties` or `level.dat`.
3. Run it from that folder. On Linux x86-64, use the commands below.

```bash
chmod +x chunker-linux-amd64
./chunker-linux-amd64 serve --host 127.0.0.1
```

Open the printed link on the same computer. Select a dimension and area, leave **Skip chunks that already exist** enabled and click **Start generation**.

## Features

- **Live map** - switch between terrain and biomes and follow generation in real time.
- **Area selection** - draw a square, circle or rectangle in the Overworld, the Nether or the End.
- **Job controls** - estimate disk usage and time, pause a job or resume it after a restart.
- **Terrain only** - leave structure placement, ores, trees and other features to the server.

<a id="performance"></a>

## Benchmarks

### chunker vs. Chunky · 2.56× the first-pass throughput

**1,545 vs. 605 chunks/s** on the same 4,225 Overworld chunks. chunker saves decorated chunks offline. Chunky runs inside Paper and finishes lighting and initial mob spawning in the same pass.

| First pass | Chunks/s | vs. Chunky | Saved status | Total to `full` |
|---|---:|---:|---|---:|
| **chunker** | **1,545** | **2.56×** | `features` | **6.81 s** |
| chunker `--terrain-only` | **2,073** | **3.43×** | `terrain` | 7.14 s |
| [Chunky on Paper](https://modrinth.com/plugin/chunky/version/IGu4woND) | 605 | 1.00× | `full` | 6.99 s |

**Time to fully generated chunks** includes Chunky finishing the remaining work after either offline mode. With default chunker settings, time on the running server fell by **42%** (6.99 s to 4.08 s). Total time fell by 0.18 s.

Medians of three runs on a Ryzen 9 9900X with 24 workers, using adapted copies of a Paper world. Timings exclude server startup and shutdown.

[Full comparison and limitations](README/en/README.md#chunker-vs-chunky) · [Offline throughput by mode](README/en/README.md#pre-generation-with-24-threads) · [Test setup and results](https://github.com/mochensky/chunker-worldgen/blob/main/README/en/README.md#performance)

## Documentation

[English guide](README/en/README.md) · [Русский](README/ru/README.md)

[Installation](README/en/README.md#installation) · [Command line](README/en/README.md#command-line) · [VPS setup](README/en/README.md#deploying-on-a-vps)

## Related projects

[chunker-worldgen](https://github.com/mochensky/chunker-worldgen) - the Rust library that generates chunks and writes the world files for chunker.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

This is an unofficial project. It is not affiliated with or endorsed by Mojang or Microsoft.
