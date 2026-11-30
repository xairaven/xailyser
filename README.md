# xailyser

**Rust-based**🦀 project implementing Deep Packet Inspection (DPI) in Rust,
consisting of a core library, a server, and a desktop client, serving as a
foundational platform for adding custom protocols.

![](https://img.shields.io/github/actions/workflow/status/xairaven/xailyser/release.yml?style=flat&label=build)
![](https://img.shields.io/github/actions/workflow/status/xairaven/xailyser/release.yml?style=flat&label=tests)
![](https://img.shields.io/github/v/release/xairaven/xailyser?style=flat)
![](https://img.shields.io/github/commit-activity/m/xairaven/xailyser?style=flat)
![](https://img.shields.io/github/license/xairaven/xailyser?style=flat)
![](https://img.shields.io/github/issues/xairaven/xailyser?style=flat)

---

### 🚀 Project Overview

**xailyser** is designed as a diploma project that splits into three Rust components:
- **DPI Library:** A core Rust crate providing packet capture and protocol parsing functionality. It is the foundation for extending new or custom protocols.
- **Server:** A backend application using the DPI library to capture packets via `libpcap`, analyze traffic, aggregate statistics, and expose a WebSocket API streaming JSON frames.
- **Client:** A cross-platform desktop UI (Windows, Linux, macOS) visualizing overall traffic statistics and charts in real time.

This modular structure makes it easy to add new protocols, swap out components, or integrate into other systems.

![](./readme-resources/dashboard.png)

### 🔍 Key Features
- **Extensive Settings:** compression levels, localization, themes, and more
- **Server Configuration:** choose network interfaces, set access password
- **Protocol Inspector:** built‑in support for 12 protocols in version 1.0.0
- **Traffic Statistics:** overall byte and packet counters with real‑time charts
- **User Profiles:** login profiles for multiple devices
- **Device Aliases:** assign friendly names to MAC addresses
- **OUI Detection:** vendor lookup via Wireshark OUI database
- **Port Detection:** service identification using IANA port database
- **Packet Details:** view detailed metadata and payload info for each packet
- **Extensible DPI Library:** foundation for adding custom protocol parsers

And more: **heartbeat system**, **logging**, etc.

![](./readme-resources/inspector.png)

### 🛠️ Technology Stack

| **Component**         | **Description**                    |
|-----------------------|------------------------------------|
| Programming Languages | Rust, bash, powershell             |
| Packet Capture        | libpcap                            |
| Parsing               | nom                                |
| Data Enrichment       | Wireshark OUI DB + IANA port DB    |
| Server Concurrency    | std::thread + `crossbeam` channels |
| Communication         | WebSocket, `tungstenite-rs`        |
| UI Library            | egui                               |
| Themes                | egui-aesthetix                     |

**Available Protocols**: Arp, DHCP v4/v6, DNS, Ethernet II, HTTP, ICMP v4/v6, IP v4/v6, TCP, UDP.

![](./readme-resources/stats.png)

### 📦 Precompiled Binaries

Precompiled binaries for Windows, Linux and MacOS can be found in the [latest releases](https://github.com/xairaven/xailyser/releases/latest).

### 🔨 Building from Source

1. Ensure you are using the latest stable version of Rust:
   ```bash
   rustup update
   ```

2. Build and run the application:
   ```bash
   cargo run --package client --release
   cargo run --package server --release
   ```

If you are using **Windows**, download the **[WinPcap Developer's Pack](https://www.winpcap.org/devel.htm)**. You will need the `Packet.lib` file, which is located in `WpdPack/Lib/x64/`.

There are a couple of ways to link it:
- Set the `LIB` environment variable to the path of this file.
- Projects include a special `build.rs` files. They specify the search for libraries to link in the `lib` directory, if such a directory exists at the root of the workspace.
- **A less recommended option:** add the file to the *toolchain libraries*. An example path is:

```
C:\Users\<Your-User>\.rustup\toolchains\<Your-Toolchain>\lib\rustlib\<Same-Toolchain>\lib\Packet.lib
```

### ⚠️ Running on Windows:
You'll likely need to install [Npcap](https://npcap.com/#download). During installation, make sure to check the option "Install Npcap in WinPcap API-compatible Mode."

### ⚠️ Running on Linux:
`libpcap` is already installed on most Linux distros. However, capturing packets requires the `CAP_NET_RAW` capability, which regular users don't have. Only the **server** needs it; the client runs without any extra privileges.

Without it, the server still starts and the client can connect and read the server settings, but selecting a network interface fails. The server log shows:

```
Pcap Library error: libpcap error: Attempt to create packet socket failed - CAP_NET_RAW may be required
```

Instead of running the server under `sudo` (which grants far more than needed), grant just this capability to the server binary:

```bash
sudo setcap cap_net_raw+ep /path/to/server
```

Check that it was applied:

```bash
getcap /path/to/server
# /path/to/server cap_net_raw=ep
```

Keep in mind:
- **Capabilities belong to the binary file, not to its name or path.** Any time the file is replaced, they are lost and `setcap` must be run again. This includes every `cargo build` / `cargo run` that rebuilds the server, and unpacking a new release over the old one.
- When building from source, build first and then grant the capability to the resulting binary (running `cargo run` afterwards may rebuild it and drop the capability again):
  ```bash
  cargo build --package server --release
  sudo setcap cap_net_raw+ep target/release/server
  ./target/release/server
  ```
- The provided `start.sh` script runs `./server` from its own directory, so grant the capability to the `server` binary next to it.
- File capabilities are ignored on file systems mounted with `nosuid` (often `/tmp`, removable drives or some network shares). If `getcap` shows the capability but capturing still fails, move the server to another location.
- If capturing still fails on your setup, you can additionally grant `cap_net_admin`: `sudo setcap cap_net_raw,cap_net_admin+ep /path/to/server`.
- To remove the capabilities: `sudo setcap -r /path/to/server`.

![](./readme-resources/server.png)

**Encounter any issues?** Feel free to open an issue (or make a **pull-request**), and I'll likely help you out.

### 📌 Additional Dependencies (Linux)

On Linux systems, you may need to install the following dependencies:

   ```bash
   sudo apt install libpcap-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
   ```

### 📌 Additional Dependencies (Fedora)

On Fedora systems, you may need to install:

   ```bash
   dnf install libpcap-devel clang clang-devel clang-tools-extra libxkbcommon-devel pkg-config openssl-devel libxcb-devel gtk3-devel atk fontconfig-devel
   ```

### 📰 License

This project is licensed under the [GPL-3.0 License](LICENSE).

### 🎆 Contributing

Contributions are welcome! Please fork the repository and create a pull request with your changes.

![](./readme-resources/logo.png)
