# chunker

A Minecraft Java Edition 26.3 world pre-generator written in Rust. Select an area on a live map or use the command line to generate chunks before players explore them.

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
