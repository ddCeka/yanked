# yanked

A CLI tool to download specific GitHub directories or files.

## Installation

### From source

**Prerequisites:** Requires **Rust 1.85.0 or newer** (Rust 2024 edition).

**Termux (Android) support:** `yanked` links against system OpenSSL via `native-tls`:

```bash
pkg install rust openssl pkg-config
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
yanked 0.1.0
Download GitHub directories/files

Usage:
  yanked [OPTIONS] <URLS> [PATH]

Arguments:
  <URLS>  URLs for GitHub directories or files to download. You can pass a single URL or multiple comma-delimited URLs
  [PATH]

Options:
  -z, --zip                Download and zip directories
  -q, --quiet              Disable verbose logging
      --set-token <TOKEN>  Save GitHub personal access token to ~/.config/yanked/config.toml
  -h, --help               Print help
  -V, --version            Print version
```

## Configuration (Optional)

Providing a GitHub personal access token raises API rate limits and grants access to private repositories.

* **Save via CLI:**
  ```bash
  yanked --set-token ghp_yourtokenhere
  ```
  This saves your token to `~/.config/yanked/config.toml` (with `0600` permissions on Unix/Termux).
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
[2/2] Downloaded 1 directory.
```

### Download a single file

```console
$ yanked https://github.com/ddCeka/cuaca/blob/master/README.md
[1/2] Cloning "https://github.com/ddCeka/cuaca/blob/master/README.md"...
[1/3] 🔍 Validating url...
[2/3] 🚚 Downloading...
+ README.md
[3/3] ✨ Downloaded successfully.
[2/2] Downloaded 1 directory.
```

### Download and zip

```console
$ yanked --zip https://github.com/ddCeka/cuaca/blob/master/README.md
[1/2] Cloning "https://github.com/ddCeka/cuaca/blob/master/README.md"...
[1/5] 🔍 Validating url...
[2/5] 🚚 Downloading...
+ README.md
[3/5] ✨ Downloaded successfully.
[4/5] 📦 Zipping...
[+] Adding file "./README.md" as "README.md"...
[+] Zip archived as "README.md.zip".
[5/5] ✨ Zipped successfully.
[2/2] Downloaded 1 directory.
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
