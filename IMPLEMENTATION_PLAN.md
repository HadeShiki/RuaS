# RuaS - Roblox Launcher Implementation Plan

## Project Overview
**RuaS** is a premium, custom Roblox launcher built with Rust, Tauri v2, and SvelteKit, inspired by Bloxstrap's functionality and user experience. The application features automatic updates via GitHub Releases, a modular architecture, and a "Pro Max" designer-level UI/UX.

---

## Architecture Principles

### Separation of Concerns
```
┌─────────────────────────────────────────────────────────────┐
│                      RuaS Application                        │
├──────────────────┬──────────────────┬────────────────────────┤
│    Frontend      │    Backend       │      Shared            │
│   (SvelteKit)    │    (Rust)        │   (Types/Contracts)    │
├──────────────────┼──────────────────┼────────────────────────┤
│ • UI Components  │ • Core Logic     │ • Tauri Commands       │
│ • State Mgmt     │ • System Ops     │ • Event Types          │
│ • Theme System   │ • Plugins        │ • Config Schemas       │
│ • Routing        │ • IPC Bridge     │ • Error Types          │
└──────────────────┴──────────────────┴────────────────────────┘
```

### Modularity Rules
- **Single Responsibility**: Each module has one clear purpose
- **Loose Coupling**: Modules communicate via well-defined interfaces
- **High Cohesion**: Related functionality grouped together
- **Testability**: Pure logic separated from side effects
- **Extensibility**: Plugin architecture for future features

---

## Backend Architecture (Rust/Tauri v2)

### Module Structure
```
src-tauri/src/
├── lib.rs                    # Entry point, plugin registration
├── main.rs                   # Binary entry
├── core/
│   ├── mod.rs               # Core re-exports
│   ├── error.rs             # Unified error types
│   ├── config.rs            # App configuration
│   └── events.rs            # Event system
├── modules/
│   ├── mod.rs               # Module registry
│   ├── launcher/            # Roblox game launching
│   │   ├── mod.rs
│   │   ├── detector.rs      # Roblox installation detection
│   │   ├── protocol.rs      # roblox-player:// protocol handling
│   │   ├── process.rs       # Process spawning & management
│   │   └── args.rs          # Launch argument building
│   ├── updater/             # GitHub Releases auto-updater
│   │   ├── mod.rs
│   │   ├── github.rs        # GitHub API client
│   │   ├── checker.rs       # Version checking
│   │   ├── downloader.rs    # Asset downloading
│   │   └── installer.rs     # Update installation
│   ├── settings/            # Persistent configuration
│   │   ├── mod.rs
│   │   ├── schema.rs        # Settings schema
│   │   ├── store.rs         # Tauri store integration
│   │   └── migration.rs     # Settings migration
│   ├── logging/             # Structured logging
│   │   ├── mod.rs
│   │   └── init.rs
│   └── deep_link/           # URI scheme handling
│       ├── mod.rs
│       └── handler.rs
├── commands/                # Tauri command definitions
│   ├── mod.rs
│   ├── launcher.rs
│   ├── updater.rs
│   ├── settings.rs
│   └── system.rs
└── ipc/                     # Frontend-backend contracts
    ├── mod.rs
    ├── launcher.rs
    ├── updater.rs
    └── settings.rs
```

### Key Dependencies (Cargo.toml)
```toml
[dependencies]
# Core
tauri = { version = "2", features = ["macros"] }
tauri-plugin-opener = "2"
tauri-plugin-store = "2"
tauri-plugin-updater = "2"
tauri-plugin-log = "2"
tauri-plugin-deep-link = "2"
tauri-plugin-process = "2"
tauri-plugin-shell = "2"
tauri-plugin-fs = "2"
tauri-plugin-dialog = "2"
tauri-plugin-http = "2"
tauri-plugin-notification = "2"

# System
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_with = "3"
thiserror = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
semver = "1"
directories = "5"
which = "6"
winreg = { version = "0.11", target = "x86_64-pc-windows-msvc" }

# Utilities
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
anyhow = "1"
```

---

## Frontend Architecture (SvelteKit 5)

### Module Structure
```
src/
├── app.html                 # HTML template
├── app.css                  # Global styles, CSS variables
├── lib/
│   ├── index.ts             # Public exports
│   ├── components/          # Reusable UI components
│   │   ├── index.ts
│   │   ├── ui/              # Base UI primitives
│   │   │   ├── Button.svelte
│   │   │   ├── Card.svelte
│   │   │   ├── Input.svelte
│   │   │   ├── Select.svelte
│   │   │   ├── Toggle.svelte
│   │   │   ├── Tooltip.svelte
│   │   │   ├── Modal.svelte
│   │   │   ├── Toast.svelte
│   │   │   ├── Avatar.svelte
│   │   │   ├── Badge.svelte
│   │   │   ├── Progress.svelte
│   │   │   ├── Tabs.svelte
│   │   │   ├── Sidebar.svelte
│   │   │   └── index.ts
│   │   ├── launcher/        # Launcher-specific components
│   │   │   ├── GameCard.svelte
│   │   │   ├── LaunchButton.svelte
│   │   │   ├── ServerList.svelte
│   │   │   ├── RobloxStatus.svelte
│   │   │   └── index.ts
│   │   ├── settings/        # Settings components
│   │   │   ├── SettingsSection.svelte
│   │   │   ├── SettingsToggle.svelte
│   │   │   ├── SettingsSelect.svelte
│   │   │   ├── KeybindInput.svelte
│   │   │   └── index.ts
│   │   └── updater/         # Update components
│   │       ├── UpdateBanner.svelte
│   │       ├── UpdateModal.svelte
│   │       ├── ChangelogView.svelte
│   │       └── index.ts
│   ├── stores/              # Svelte 5 runes-based stores
│   │   ├── index.ts
│   │   ├── launcher.ts      # Game launch state
│   │   ├── settings.ts      # User preferences
│   │   ├── updater.ts       # Update state
│   │   ├── theme.ts         # Theme management
│   │   └── notifications.ts # Toast notifications
│   ├── hooks/               # Reusable logic
│   │   ├── index.ts
│   │   ├── useTauri.ts      # Tauri API wrappers
│   │   ├── useSettings.ts
│   │   ├── useLauncher.ts
│   │   └── useUpdater.ts
│   ├── types/               # TypeScript definitions
│   │   ├── index.ts
│   │   ├── launcher.ts
│   │   ├── updater.ts
│   │   ├── settings.ts
│   │   └── ipc.ts
│   ├── utils/               # Pure utilities
│   │   ├── index.ts
│   │   ├── format.ts
│   │   ├── validation.ts
│   │   └── constants.ts
│   ├── styles/              # Design system
│   │   ├── index.css
│   │   ├── variables.css    # Design tokens
│   │   ├── themes.css       # Theme definitions
│   │   ├── animations.css   # Motion tokens
│   │   └── layout.css       # Layout utilities
│   └── api/                 # Backend communication
│       ├── index.ts
│       ├── launcher.ts
│       ├── updater.ts
│       └── settings.ts
├── routes/
│   ├── +layout.svelte       # Root layout
│   ├── +layout.ts           # Layout config
│   ├── +page.svelte         # Dashboard/Home
│   ├── settings/
│   │   ├── +page.svelte     # Settings page
│   │   ├── general/
│   │   │   └── +page.svelte
│   │   ├── appearance/
│   │   │   └── +page.svelte
│   │   ├── advanced/
│   │   │   └── +page.svelte
│   │   └── about/
│   │       └── +page.svelte
│   └── launch/
│       └── [placeId]/
│           └── +page.svelte # Game launch page
├── static/                  # Static assets
│   ├── icons/
│   ├── images/
│   └── fonts/
└── hooks.client.ts          # Client-side hooks
```

---

## Design System - "Pro Max" Aesthetic

### Color Palette (CSS Variables)
```css
:root {
  /* Brand */
  --brand-50: #f0f7ff;
  --brand-100: #e0efff;
  --brand-500: #0066cc;
  --brand-600: #0052a3;
  --brand-700: #004080;

  /* Surface (Dark-first, premium) */
  --surface-0: #0a0e14;      /* Deep background */
  --surface-1: #111820;      /* Card background */
  --surface-2: #1a2230;      /* Elevated surface */
  --surface-3: #242e3e;      /* Hover states */
  --surface-border: #2a3548;

  /* Content */
  --text-primary: #f0f4fa;
  --text-secondary: #a0aec0;
  --text-muted: #6b7a94;
  --text-inverse: #0a0e14;

  /* Accent */
  --accent-green: #00d47e;
  --accent-amber: #ffb800;
  --accent-red: #ff4757;
  --accent-purple: #a855f7;

  /* Semantic */
  --success: var(--accent-green);
  --warning: var(--accent-amber);
  --error: var(--accent-red);
  --info: var(--brand-500);

  /* Motion */
  --duration-instant: 0ms;
  --duration-fast: 120ms;
  --duration-normal: 200ms;
  --duration-slow: 320ms;
  --ease-standard: cubic-bezier(0.4, 0, 0.2, 1);
  --ease-emphasized: cubic-bezier(0.2, 0, 0, 1);
  --ease-spring: cubic-bezier(0.34, 1.56, 0.64, 1);

  /* Layout */
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 16px;
  --radius-xl: 24px;
  --radius-full: 9999px;

  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 24px;
  --space-6: 32px;
  --space-8: 48px;

  /* Shadows */
  --shadow-sm: 0 1px 2px rgba(0,0,0,0.3);
  --shadow-md: 0 4px 12px rgba(0,0,0,0.4);
  --shadow-lg: 0 12px 32px rgba(0,0,0,0.5);
  --shadow-glow: 0 0 24px rgba(0,102,204,0.3);
}
```

### Typography Scale
```css
/* Font stack: Inter Variable + System fallbacks */
--font-sans: 'Inter Variable', 'Inter', system-ui, -apple-system, sans-serif;
--font-mono: 'JetBrains Mono Variable', 'JetBrains Mono', monospace;

/* Type scale */
--text-xs: 0.75rem;    /* 12px */
--text-sm: 0.875rem;   /* 14px */
--text-base: 1rem;     /* 16px */
--text-lg: 1.125rem;   /* 18px */
--text-xl: 1.25rem;    /* 20px */
--text-2xl: 1.5rem;    /* 24px */
--text-3xl: 2rem;      /* 32px */
--text-4xl: 2.5rem;    /* 40px */
```

---

## Core Features Implementation

### 1. Roblox Game Launching
- **Installation Detection**: Registry (Windows), standard paths (macOS/Linux)
- **Protocol Handling**: `roblox-player://` URI scheme registration
- **Launch Arguments**: Place ID, job ID, authentication ticket, custom args
- **Process Management**: Track running instances, clean shutdown
- **Game Info**: Fetch game metadata via Roblox APIs

### 2. Auto-Updater (GitHub Releases)
- **Version Check**: Poll GitHub Releases API on startup + interval
- **Changelog Display**: Render markdown release notes
- **Background Download**: Download with progress, resume support
- **Silent Install**: Apply update on next launch
- **Rollback**: Keep previous version for emergency rollback

### 3. Settings System
- **Categories**: General, Appearance, Advanced, About
- **Persistence**: Tauri Plugin Store (encrypted on disk)
- **Migration**: Versioned schema with automatic migration
- **Validation**: Client + server-side validation
- **Hot Reload**: Apply changes without restart where possible

### 4. Premium UI/UX
- **Animations**: Framer Motion equivalent via Svelte transitions
- **Micro-interactions**: Hover, press, focus states on all controls
- **Loading States**: Skeleton screens, progress indicators
- **Empty States**: Illustrated, helpful empty states
- **Error States**: Inline, toast, and modal error handling
- **Keyboard Navigation**: Full focus management, shortcuts
- **Accessibility**: ARIA, semantic HTML, reduced motion

---

## Development Phases

### Phase 1: Foundation (Week 1)
- [ ] Project setup with proper tooling
- [ ] Rust module structure & error handling
- [ ] SvelteKit design system (CSS variables, components)
- [ ] Tauri configuration & plugin setup
- [ ] Type-safe IPC contracts

### Phase 2: Core Launcher (Week 2)
- [ ] Roblox installation detection
- [ ] Protocol registration & handling
- [ ] Game launch flow with arguments
- [ ] Process tracking & management
- [ ] Basic launch UI

### Phase 3: Auto-Updater (Week 3)
- [ ] GitHub Releases integration
- [ ] Version comparison & checking
- [ ] Background download with progress
- [ ] Update installation & rollback
- [ ] Update UI (banner, modal, changelog)

### Phase 4: Settings & Polish (Week 4)
- [ ] Settings schema & persistence
- [ ] Settings UI with all categories
- [ ] Theme system (light/dark/system)
- [ ] Keyboard shortcuts
- [ ] Animations & micro-interactions

### Phase 5: Premium Polish (Week 5)
- [ ] Onboarding flow
- [ ] Game library / history
- [ ] Server browser integration
- [ ] Performance optimization
- [ ] Accessibility audit
- [ ] Distribution packaging

---

## Quality Standards

### Code Quality
- **Rust**: `clippy` pedantic, `rustfmt`, `deny(warnings)`
- **TypeScript**: `strict: true`, `eslint`, `prettier`
- **Tests**: Unit tests for pure logic, integration for IPC
- **Documentation**: Public APIs documented with examples

### Performance Targets
- **Cold Start**: < 800ms to interactive
- **Launch Latency**: < 200ms from click to Roblox process spawn
- **Memory**: < 150MB idle, < 300MB during launch
- **Bundle Size**: < 15MB frontend, < 25MB backend

### UX Benchmarks
- **Frame Rate**: 60fps all animations
- **Interaction Latency**: < 16ms response
- **Visual Polish**: No layout shift, smooth transitions

---

## Distribution

### Build Pipeline
```yaml
# GitHub Actions workflow
- Matrix: windows-latest, macos-latest, ubuntu-latest
- Steps: lint → test → build → sign → package → release
- Artifacts: .msi/.exe, .dmg, .AppImage/.deb
- Auto-release: Tag push triggers draft release
```

### Update Channel
- **Stable**: GitHub Releases (tagged versions)
- **Beta**: Pre-release tags
- **Nightly**: CI builds (optional)

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Roblox protocol changes | Abstract protocol layer, monitor Roblox updates |
| GitHub API rate limits | Cache responses, exponential backoff |
| Windows AV false positives | Code signing, allowlist submission |
| Tauri v2 breaking changes | Pin versions, test on beta |
| Platform-specific bugs | CI matrix, conditional compilation |

---

## Success Metrics

- **Launch Success Rate**: > 99.5%
- **Update Adoption**: > 90% within 7 days
- **User Satisfaction**: > 4.5/5 (if surveyed)
- **Crash Rate**: < 0.1% sessions
- **Performance**: All targets met

---

*This plan serves as the architectural north star. Implementation details may evolve based on technical discoveries.*