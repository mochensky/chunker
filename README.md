# chunker

![chunker](README/assets/banner_en.png)

Pre-generates [Minecraft: Java Edition](https://www.minecraft.net) worlds without running the server: put it next to the server on a VPS, open the page by IP, choose an area on the live map and get the same chunks as from the vanilla server, only faster.

> [!NOTE]
> This is an unofficial project. It is not affiliated with or endorsed by Mojang or Microsoft.

## Documentation:
 - ### [English](README/en/README.md)
 - ### [Русский](README/ru/README.md)

## Features

![Live map while an area is being generated](README/assets/map-en.png)

**Generation**

- generates finished chunks with structures, ores, trees and structure mobs, or terrain only;
- works in the Overworld, the Nether and the End and takes the world's data packs into account;
- generates all structures, none or only the chosen ones;
- does not touch chunks that already exist, unless you allow it.

**Web interface**

- shows a live map of the terrain and biomes that fills in during generation;
- lets you choose a square, a circle or a rectangle with the mouse;
- estimates the number of chunks, the disk space and the time before the start;
- pauses, resumes and cancels a task, also after the program is restarted;
- works on a phone, in English and Russian.

**Servers**

- opens worlds of the vanilla server, of Paper and of single-player games;
- takes into account the seeds from `spigot.yml` and the Paper settings and the worlds created by plugins;
- locks the world like the server does and refuses to write while the server is running;
- a single file for Windows, Linux and macOS or a Docker image, everything is also available from the command line.

## Supported versions

| Minecraft Java Edition | Since chunker |
|---|---|
| 26.4.1 | 1.0.0 |
| 26.4 | 1.0.0 |
| 26.3 | 0.1.0 |

## Quick start

Ready-made builds for Windows, Linux and macOS are on the [releases](https://github.com/mochensky/chunker/releases/latest) page. There is also a [Docker image](README/en/README.md#docker).

Or build the project yourself:

```bash
git clone https://github.com/mochensky/chunker
cd chunker
cargo build --release --locked
```

Stop the Minecraft server, put the program into its folder and run it:

```bash
chmod +x chunker-linux-amd64
./chunker-linux-amd64
```

Open the printed link in the browser, choose an area and click **Start generation**. The full instructions, including running on a VPS, are in the [documentation](README/en/README.md).

> [!WARNING]
> Make a backup of the world first. Keep the link private: anyone who has it can start a generation.

## Performance

Finished Overworld chunks generated and saved per second, 24 threads on a Ryzen 9 9900X:

| Minecraft | Chunks/s | Terrain only, chunks/s |
|---|---:|---:|
| 26.4.1 | **1,512** | **2,068** |
| 26.3 | **1,485** | **2,020** |

The setup and the comparison with Chunky are in the [documentation](README/en/README.md#performance).

## Also

[chunker-worldgen](https://github.com/mochensky/chunker-worldgen) - the Rust library behind chunker, from me. Use it if you want to generate Minecraft chunks in your own program.

## License

MIT or Apache-2.0
