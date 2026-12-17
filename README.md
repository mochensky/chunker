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

### chunker vs. Chunky

On 4,225 Overworld chunks, the default offline pass reduced generation time on the running server by **42%**. Total time to fully generated chunks changed by just 0.18 s.

| Workflow | Offline | On Paper | Total to `full` |
|---|---:|---:|---:|
| [Chunky](https://modrinth.com/plugin/chunky/version/IGu4woND) alone | - | 6.99 s | 6.99 s |
| chunker + Chunky | 2.73 s | **4.08 s** | **6.81 s** |
| chunker `--terrain-only` + Chunky | 2.04 s | 5.12 s | 7.14 s |

Medians of three runs on a Ryzen 9 9900X with 24 workers. We adapted copies of the Paper world for the test. Chunky finished the remaining work in both offline workflows. Totals are medians of individual runs and exclude server startup and shutdown.

[Full comparison and limitations](README/en/README.md#chunker-vs-chunky) · [Offline throughput by mode](README/en/README.md#pre-generation-with-24-threads) · [Test setup and results](https://github.com/mochensky/chunker-worldgen/blob/main/README/en/README.md#performance)

## Documentation

[English guide](README/en/README.md) · [Русский](README/ru/README.md)

[Installation](README/en/README.md#installation) · [Command line](README/en/README.md#command-line) · [VPS setup](README/en/README.md#deploying-on-a-vps)

## Related projects

[chunker-worldgen](https://github.com/mochensky/chunker-worldgen) - the Rust library that generates chunks and writes the world files for chunker.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

This is an unofficial project. It is not affiliated with or endorsed by Mojang or Microsoft.
