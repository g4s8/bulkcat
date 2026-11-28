# bulkcat

Print matching text files with filename headers and configurable directory depth.
Files detected as binary are marked with `(binary)` and their contents are skipped.

## Install

### Void Linux

Add the [XBPS repository](https://void.g4s8.wtf/index.html) by adding this line to
`/etc/xbps.d/10-g4s8.conf`:

```conf
repository=https://void.g4s8.wtf/repo2
```

Then run as root to install `bulkcat`:

```sh
sudo xbps-install -S bulkcat
```

### From source

With stable Rust installed, run from the repository root:

```sh
cargo install --path . --locked
```

## Usage

```sh
bulkcat --depth 3 --dir ./foo '**/*.txt'
```

- `--depth` is required: `1` includes direct children only; `0` means unlimited depth.
- `--dir` sets the base directory (default: `.`).
- The optional glob matches paths relative to the base directory (default: `**`).
  Quote it to prevent shell expansion.

Each text file starts with a `# path/to/file` header. Binary files use
`# path/to/file (binary)`.

