# chunker

A world pre-generator for Minecraft Java Edition written in Rust. Select an area on a live map or use the command line to generate chunks before players explore them.

Only **Minecraft Java Edition 26.3** is currently supported. Support for other versions is planned.

> [!NOTE]
> This is an unofficial project. It is not affiliated with or endorsed by Mojang or Microsoft.

## Documentation

- ### [English](README/en/README.md)
- ### [Русский](README/ru/README.md)

## Features

- **Live map** - switch between terrain and biomes, select an area and follow generation in your browser.
- **Area selection** - generate a square, circle or rectangle in the Overworld, the Nether or the End.
- **Estimates** - check the chunk count, expected disk usage and estimated time before starting.
- **Job controls** - pause, resume or cancel a job. Resume interrupted jobs after a restart.
- **Terrain only** - let the server place structures and features when it loads the chunks.
- **Command line** - run a job without starting the web interface.

## Performance

### Pre-generation with 24 threads

On a Ryzen 9 9900X, chunker generated **1,875 chunks/s** in terrain-only mode and **1,287 chunks/s** in the default mode. Skipping decoration increased median job throughput by **46%**.

| Mode | Median chunks/s | Work left for the server |
|---|---:|---|
| `--terrain-only` | **1,875** | Place structure pieces, ores, trees and other features, then handle lighting and initial mob spawning |
| Default | **1,287** | Handle lighting and initial mob spawning |

These are the final rates reported by `chunker generate` across nine jobs per mode, including region writes. With process startup and shutdown included, the medians were 1,788 and 1,239 chunks/s, respectively.

### Chunky on Paper

[Chunky](https://modrinth.com/plugin/chunky/version/IGu4woND) runs inside a Minecraft server. Paper keeps ticking and managing loaded chunks while the plugin runs. chunker writes region files with the server stopped. This leaves lighting and initial mob spawning for the server, plus decoration in terrain-only mode.

On the same **4,225 Overworld chunks**, the offline step took **2.73 s** by default or **2.04 s** with `--terrain-only`. The table includes the work needed to bring every target chunk to `full` with Paper and Chunky.

| Workflow | Offline step | Total to `full` | Chunks/s to `full` |
|---|---:|---:|---:|
| Chunky, 6 Paper workers (default here) | - | 8.54 s | 494 |
| Chunky, 24 Paper workers | - | 6.99 s | 605 |
| chunker + Chunky, 24 workers | 2.73 s | 6.81 s | 620 |
| chunker `--terrain-only` + Chunky, 24 workers | 2.04 s | 7.14 s | 592 |

Medians of three runs per workflow on the Ryzen 9 9900X. Timings include `save-all flush` and exclude Paper startup and shutdown. The test did not isolate the cost of server ticks.

With 24 workers, the default offline pass reduced median time spent on the running server from **6.99 s to 4.08 s** (42%). Total time to `full` changed by only 0.18 s. Three trials on one area are too few to establish a consistent overall lead.

> [!IMPORTANT]
> Paper 26.3 build 277 stored generation settings per dimension. chunker could not open that layout directly. For these tests only, a copy of the Overworld settings was placed at the vanilla world-level path in disposable copies. chunker skipped the unsupported `paper` data pack.

### Single-thread comparison with Java

On a Ryzen 9 9900X, the Rust terrain benchmark generated **1.52 times as many chunks per second** as the Java oracle. Both ran one generation thread over the same 400 Overworld chunks. The table shows medians across five runs.

| Implementation | Median time per chunk | Chunks/s |
|---|---:|---:|
| chunker-worldgen 0.2.1 (Rust) | **5.17 ms** | **194** |
| Minecraft 26.3 (Java oracle) | 7.85 ms | 127 |

The Java oracle calls the vanilla server classes through reflection and builds temporary neighbor chunks. These numbers include that overhead and exclude structures, decoration, lighting and disk writes. Full server and Chunky throughput can differ.

[Benchmark setup and individual results](https://github.com/mochensky/chunker-worldgen/blob/main/README/en/README.md#performance)

## Quick start

> [!IMPORTANT]
> Stop the server or close the single-player world and make a backup before writing to it.

Download the binary for your platform from [Releases](https://github.com/mochensky/chunker/releases/latest). For example, on Linux x86-64, put the binary next to `server.properties` or `level.dat` and run it from that folder.

```bash
chmod +x chunker-linux-amd64
./chunker-linux-amd64 serve --host 127.0.0.1
```

Open the printed link on the same computer. Choose the dimension and area, leave **Skip chunks that already exist** enabled and click **Start generation**.

See [Installation](README/en/README.md#installation) for other platforms and source builds, [Command line](README/en/README.md#command-line) for unattended jobs and [VPS setup](README/en/README.md#deploying-on-a-vps) for remote access.

## Related projects

[chunker-worldgen](https://github.com/mochensky/chunker-worldgen) - the Rust library that generates chunks and writes the world files for chunker.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
