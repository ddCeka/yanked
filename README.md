# yanked

A cli tool to download specific GitHub directories or files.

# Installation

### From git

```bash
git clone https://github.com/ddCeka/yanked
cd yanked
cargo build --release
```

# Usage

```bash
yanked 0.1.0

Download specific GitHub directories or files

USAGE:
    yanked [OPTIONS] <url>...

ARGS:
    <url>...
            URL to the GitHub directory or file. You can pass a single URL or multiple
            comma-delimited URLs e.g.

            https://github.com/fpic/linpeace.py,https://github.com/s0xf/r2gihdra.c,https://github.com/fpic/defpol/master

OPTIONS:
    -h, --help
            Print help information

    -V, --version
            Print version information

    -z
            Download zipped directory
```

# Examples

### Download a specific folder

```bash
$ yanked https://github.com/ddCeka/yanked
```

```bash
$ yanked https://github.com/ddCeka/yanked/tree/master/src
```

### Download a file

```bash
$ yanked https://github.com/ddCeka/yanked/tree/master/src/main.rs
```
