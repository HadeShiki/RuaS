# RuaS - Premium Roblox Launcher

A modern, feature-rich Roblox launcher built with **Rust**, **Tauri v2**, and **SvelteKit 5**. Inspired by Bloxstrap, RuaS provides a premium user experience with automatic updates, custom launch arguments, and a beautiful dark-first interface.

## ✨ Features

- 🚀 **Fast Game Launching** - Launch Roblox games instantly with custom arguments
- 🔄 **Auto-Updates** - Automatic updates via GitHub Releases with changelog
- 🎨 **Premium UI** - Dark-first design with DaisyUI, customizable themes & accents
- ⚙️ **Advanced Settings** - Launch args, update channels, keyboard shortcuts, custom CSS
- 📊 **Process Management** - View and manage active Roblox processes
- 🌐 **Protocol Handling** - Handle `roblox-player://` links system-wide
- 🌍 **Cross-Platform** - Windows, macOS, and Linux support
- 🔒 **Privacy-First** - No telemetry by default, local-only data storage

## 🛠 Tech Stack

| Layer | Technology |
|-------|------------|
| **Backend** | Rust + Tauri v2 |
| **Frontend** | SvelteKit 5 + TypeScript |
| **Styling** | Tailwind CSS v4 + DaisyUI |
| **State** | Svelte 5 Runes + Local Storage |
| **IPC** | Tauri Commands + Events |

## 📦 Project Structure

```
RuaS/
├── src/                    # SvelteKit Frontend
│   ├── lib/
│   │   ├── components/     # Reusable UI components
│   │   │   ├── ui/         # Base components (Button, Card, Input, etc.)
│   │   │   ├── launcher/   # Game launch components
│   │   │   ├── settings/   # Settings components
│   │   │   └── updater/    # Update components
│   │   ├── stores/         # Svelte 5 runes-based stores
│   │   ├── hooks/          # Reusable logic hooks
│   │   ├── types/          # TypeScript definitions
│   │   ├── utils/          # Utility functions
│   │   ├── api/            # Backend API wrappers
│   │   └── styles/         # Global styles & design tokens
│   ├── routes/             # Pages & layouts
│   │   ├── settings/       # Settings pages
│   │   └── launch/         # Game launch page
│   └── app.css             # Global styles entry
├── src-tauri/              # Rust Backend
│   ├── src/
│   │   ├── core/           # Core modules (config, error, events)
│   │   ├── modules/        # Feature modules
│   │   │   ├── launcher/   # Roblox launching logic
│   │   │   ├── updater/    # GitHub Releases updater
│   │   │   ├── settings/   # Settings management
│   │   │   ├── logging/    # Structured logging
│   │   │   └── deep_link/  # Protocol handling
│   │   ├── commands/       # Tauri command definitions
│   │   └── ipc/            # Frontend-backend contracts
│   └── Cargo.toml
├── tauri.conf.json         # Tauri configuration
├── tailwind.config.js      # Tailwind + DaisyUI config
└── package.json
```

## 🚀 Getting Started

### Prerequisites

- **Rust** (latest stable) - [rustup.rs](https://rustup.rs)
- **Bun** (latest) - [bun.sh](https://bun.sh)
- **Tauri CLI** - `cargo install tauri-cli`
- **System Dependencies** - See [Tauri Prerequisites](https://tauri.app/v2/guides/getting-started/prerequisites)

### Installation

```bash
# Clone the repository
git clone https://github.com/HadeShiki/RuaS.git
cd RuaS

# Install frontend dependencies
bun install

# Install Rust dependencies (automatic on first build)
# Or manually: cd src-tauri && cargo fetch

# Development mode
bun run tauri dev

# Build for production
bun run tauri build
```

### Development Commands

```bash
# Frontend only (no Tauri)
bun run dev

# Build frontend
bun run build

# Preview build
bun run preview

# Type checking
bun run check

# Tauri development
bun run tauri dev

# Tauri build
bun run tauri build
```

## ⚙️ Configuration

### Settings File

Settings are stored in platform-appropriate config directories:
- **Windows**: `%APPDATA%\RuaS\settings.json`
- **macOS**: `~/Library/Application Support/RuaS/settings.json`
- **Linux**: `~/.config/ruas/settings.json`

### Custom CSS

Add custom CSS in Settings → Advanced → Custom CSS to override any styles:

```css
/* Example: Custom accent color */
:root {
  --color-brand-500: #your-color;
}
```

### Keyboard Shortcuts

Configure global shortcuts in Settings → Advanced:
- **Quick Launch**: `Ctrl+Shift+L` (default)
- **Toggle Window**: `Ctrl+Shift+R`
- **Open Settings**: `Ctrl+,`

## 🔧 Architecture

### Modular Backend (Rust)

Each feature is isolated in its own module:

```
src-tauri/src/
├── core/           # Shared utilities (config, errors, events)
├── modules/
│   ├── launcher/   # Roblox detection, protocol, process management
│   ├── updater/    # GitHub Releases API, download, install
│   ├── settings/   # Persistent config with migration
│   ├── logging/    # Structured logging (tracing)
│   └── deep_link/  # URI scheme registration
├── commands/       # Tauri command handlers
└── ipc/            # Type-safe TypeScript/Rust contracts
```

### Reactive Frontend (Svelte 5)

- **Stores**: Svelte 5 runes with `svelte-local-storage-store` persistence
- **Components**: DaisyUI-based with consistent design tokens
- **Hooks**: Reusable logic for Tauri API, settings, launcher, updater
- **Types**: Shared TypeScript definitions for IPC contracts

## 📱 Protocol Handling

RuaS registers `roblox-player://` and `roblox://` system-wide:

```
roblox-player://placeId=1818&jobId=uuid&gameInstanceId=uuid
roblox://placeId=1818&jobId=uuid
```

Supported parameters:
- `placeId` (required) - Roblox Place ID
- `jobId` - Specific server Job ID
- `gameInstanceId` - Game instance identifier
- `isPlayTogether` - Join as play-together
- `launchData` - Custom launch data
- `customArgs` - Comma-separated additional arguments

## 🔄 Auto-Updates

Updates are fetched from GitHub Releases:

```json
{
  "enabled": true,
  "checkIntervalHours": 4,
  "autoDownload": true,
  "autoInstall": false,
  "channel": "stable",
  "githubRepo": "lunar/ruas"
}
```

**Channels**:
- **Stable** - Production releases only
- **Beta** - Pre-releases with new features
- **Nightly** - Latest commits (may be unstable)

## 🎨 Theming

### Built-in Themes
- **System** - Follows OS preference
- **Dark** - Premium dark interface (default)
- **Light** - Clean light interface

### Accent Colors
- Blue, Purple, Green, Orange, Red, Cyan, Pink

### Customization
- CSS variables for all design tokens
- Custom CSS injection in Advanced settings
- Compact mode for dense layouts
- Reduced motion support

## 🏗 Building

### Development Build
```bash
bun run tauri dev
```

### Production Build
```bash
bun run tauri build
```

Outputs:
- **Windows**: `.msi` installer, `.exe` portable
- **macOS**: `.dmg` bundle, `.app`
- **Linux**: `.AppImage`, `.deb`, `.rpm`

### Code Signing (Windows)
Configure in `tauri.conf.json`:
```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "YOUR_CERT_THUMBPRINT",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com"
    }
  }
}
```

## 🧪 Testing

```bash
# Frontend type checking
bun run check

# Rust checks
cd src-tauri && cargo check --all-targets

# Rust tests
cd src-tauri && cargo test

# Lint
cd src-tauri && cargo clippy
```

## 📄 License

MIT License - see [LICENSE](LICENSE) for details.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting
5. Submit a pull request

## 🙏 Acknowledgments

- [Bloxstrap](https://bloxstrapp.com/) - Inspiration for features & UX
- [Tauri](https://tauri.app/) - Amazing framework
- [SvelteKit](https://kit.svelte.dev/) - Best frontend framework
- [DaisyUI](https://daisyui.com/) - Beautiful components
- [Tailwind CSS](https://tailwindcss.com/) - Utility-first styling

---

**Made with ❤️ by [Hoshi](https://github.com/HadeShiki)**
