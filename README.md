# yanked

A CLI tool to download specific GitHub directories or files.

## Installation

### Prebuilt binaries

Download the latest archive for Linux, macOS, or Windows from the [GitHub Releases](https://github.com/ddCeka/yanked/releases) page.

### From source

**Prerequisites:** Requires **Rust 1.88.0 or newer** (Rust 2024 edition).

* Linux (`x86_64` / `aarch64`): OpenSSL is vendored automatically when building from source, only a C compiler (`gcc`/`clang`), `make`, and `perl` are required.
* Termux (Android): Requires `perl` and `make` (or `clang`) to compile vendored OpenSSL:
  ```bash
  pkg install rust perl make clang
  ```

1. Clone the repository:
   ```bash
   git clone https://github.com/ddCeka/yanked
   cd yanked
   ```
2. Build the release binary:
   ```bash
   cargo build --release
   ```

## Usage

```text
yanked <version>

Download GitHub directories/files

Usage:
  yanked [OPTIONS] <URLS> [PATH]

Arguments:
  <URLS>  GitHub URL(s), comma-delimited
  [PATH]  Output directory path

Options:
  -z, --zip                Zip downloaded items
  -q, --quiet              Suppress progress logs
      --set-token <TOKEN>  Save GitHub token
  -h, --help               Print help (see more with '--help')
  -V, --version            Print version
```

## Configuration (Optional)

Providing a GitHub personal access token raises API rate limits and grants access to private repositories.

* **Save via CLI:**
  ```bash
  yanked --set-token ghp_yourtokenhere
  ```
  Saves your token to `$XDG_CONFIG_HOME/yanked/config.toml` or `~/.config/yanked/config.toml` on Unix/macOS (with `0600` permissions), and `%APPDATA%\yanked\config.toml` on Windows.
* **Environment variable override:**
  Setting `GITHUB_TOKEN` overrides the saved config file for a single run:
  ```bash
  GITHUB_TOKEN=ghp_yourtokenhere yanked <URL>
  ```

## Examples

### Download a directory

```console
$ yanked https://github.com/ddCeka/yanked/tree/master/src
[1/2] Cloning "https://github.com/ddCeka/yanked/tree/master/src"...
[1/3] 🔍 Validating url...
[2/3] 🚚 Downloading...
+ args.rs
+ file_archiver.rs
+ main.rs
+ output.rs
+ parser.rs
+ requests.rs
[3/3] ✨ Downloaded successfully.
[2/2] Downloaded 1 item.
```

### Download a single file

```console
$ yanked https://github.com/ddCeka/yanked/blob/master/README.md
[1/2] Cloning "https://github.com/ddCeka/yanked/blob/master/README.md"...
[1/3] 🔍 Validating url...
[2/3] 🚚 Downloading...
+ README.md
[3/3] ✨ Downloaded successfully.
[2/2] Downloaded 1 item.
```

### Download and zip

```console
$ yanked --zip https://github.com/ddCeka/yanked/blob/master/README.md
[1/2] Cloning "https://github.com/ddCeka/yanked/blob/master/README.md"...
[1/5] 🔍 Validating url...
[2/5] 🚚 Downloading...
+ README.md
[3/5] ✨ Downloaded successfully.
[4/5] 📦 Zipping...
[+] Adding file "README.md" as "README.md"...
[+] Zip archived as "README.md.zip".
[5/5] ✨ Zipped successfully.
[2/2] Downloaded 1 item.
```

### Download from a branch with slashes

```console
$ yanked https://github.com/ddCeka/yanked/tree/feat/new-ui/src
```

### Download to a custom output directory

```console
$ yanked https://github.com/ddCeka/yanked/tree/master/src ./custom_dir
```

### Download multiple comma-delimited URLs

```console
$ yanked https://github.com/ddCeka/yanked/tree/master/src/main.rs,https://github.com/ddCeka/yanked/tree/master/Cargo.toml
```

## License

[MIT License](LICENSE)
