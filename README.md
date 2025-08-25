# CCometixLine

[English](README.md) | [中文](README.zh.md)

A high-performance Claude Code statusline tool written in Rust with Git integration and real-time usage tracking.

![Language:Rust](https://img.shields.io/static/v1?label=Language&message=Rust&color=orange&style=flat-square)
![License:MIT](https://img.shields.io/static/v1?label=License&message=MIT&color=blue&style=flat-square)

## Screenshots

![CCometixLine](assets/img1.png)

The statusline shows: Model | Directory | Git Branch Status | Custom Segments | Context Window Information

## Features

- **High performance** with Rust native speed
- **Git integration** with branch, status, and tracking info  
- **Model display** with simplified Claude model names
- **Usage tracking** based on transcript analysis
- **Directory display** showing current workspace
- **Custom segments** with shell command execution
- **TOML configuration** with full customization support
- **Minimal design** using Nerd Font icons
- **TUI configuration interface** for easy setup

## Installation

### Quick Install (Recommended)

Install via npm (works on all platforms):

```bash
# Install globally
npm install -g @cometix/ccline

# Or using yarn
yarn global add @cometix/ccline

# Or using pnpm
pnpm add -g @cometix/ccline
```

Use npm mirror for faster download:
```bash
npm install -g @cometix/ccline --registry https://registry.npmmirror.com
```

After installation:
- ✅ Global command `ccline` is available everywhere  
- ✅ Automatically configured for Claude Code at `~/.claude/ccline/ccline`
- ✅ Ready to use immediately!

### Update

```bash
npm update -g @cometix/ccline
```

### Manual Installation

Alternatively, download from [Releases](https://github.com/Haleclipse/CCometixLine/releases):

#### Linux

#### Option 1: Dynamic Binary (Recommended)
```bash
mkdir -p ~/.claude/ccline
wget https://github.com/Haleclipse/CCometixLine/releases/latest/download/ccline-linux-x64.tar.gz
tar -xzf ccline-linux-x64.tar.gz
cp ccline ~/.claude/ccline/
chmod +x ~/.claude/ccline/ccline
```
*Requires: Ubuntu 22.04+, CentOS 9+, Debian 11+, RHEL 9+ (glibc 2.35+)*

#### Option 2: Static Binary (Universal Compatibility)
```bash
mkdir -p ~/.claude/ccline
wget https://github.com/Haleclipse/CCometixLine/releases/latest/download/ccline-linux-x64-static.tar.gz
tar -xzf ccline-linux-x64-static.tar.gz
cp ccline ~/.claude/ccline/
chmod +x ~/.claude/ccline/ccline
```
*Works on any Linux distribution (static, no dependencies)*

### macOS (Intel)

```bash  
mkdir -p ~/.claude/ccline
wget https://github.com/Haleclipse/CCometixLine/releases/latest/download/ccline-macos-x64.tar.gz
tar -xzf ccline-macos-x64.tar.gz
cp ccline ~/.claude/ccline/
chmod +x ~/.claude/ccline/ccline
```

### macOS (Apple Silicon)

```bash
mkdir -p ~/.claude/ccline  
wget https://github.com/Haleclipse/CCometixLine/releases/latest/download/ccline-macos-arm64.tar.gz
tar -xzf ccline-macos-arm64.tar.gz
cp ccline ~/.claude/ccline/
chmod +x ~/.claude/ccline/ccline
```

### Windows

```powershell
# Create directory and download
New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\.claude\ccline"
Invoke-WebRequest -Uri "https://github.com/Haleclipse/CCometixLine/releases/latest/download/ccline-windows-x64.zip" -OutFile "ccline-windows-x64.zip"
Expand-Archive -Path "ccline-windows-x64.zip" -DestinationPath "."
Move-Item "ccline.exe" "$env:USERPROFILE\.claude\ccline\"
```

### Claude Code Configuration

Add to your Claude Code `settings.json`:

**Linux/macOS:**
```json
{
  "statusLine": {
    "type": "command", 
    "command": "~/.claude/ccline/ccline",
    "padding": 0
  }
}
```

**Windows:**
```json
{
  "statusLine": {
    "type": "command", 
    "command": "%USERPROFILE%\\.claude\\ccline\\ccline.exe",
    "padding": 0
  }
}
```

### Build from Source

```bash
git clone https://github.com/Haleclipse/CCometixLine.git
cd CCometixLine
cargo build --release

# Linux/macOS
mkdir -p ~/.claude/ccline
cp target/release/ccometixline ~/.claude/ccline/ccline
chmod +x ~/.claude/ccline/ccline

# Windows (PowerShell)
New-Item -ItemType Directory -Force -Path "$env:USERPROFILE\.claude\ccline"
copy target\release\ccometixline.exe "$env:USERPROFILE\.claude\ccline\ccline.exe"
```

## Usage

```bash
# Basic usage (displays all enabled segments)
ccline

# Show help
ccline --help

# Print current configuration  
ccline --print

# Initialize configuration file
ccline --init

# Validate configuration
ccline --check

# TUI configuration mode
ccline --config
```

## Segments

### Built-in Segments

CCometixLine includes these built-in segments:

- **Model**: Displays simplified Claude model names (`claude-4-sonnet` → `Sonnet 4`)
- **Directory**: Shows current workspace directory name
- **Git**: Branch name, status indicators, and remote tracking
- **Usage**: Context window token usage and percentage
- **Update**: Available updates notification

### Custom Segments

Create unlimited custom segments using shell commands - show system stats, Docker containers, time, weather, or any command output.

**Git Status Indicators:**
- `✓` Clean, `●` Dirty, `⚠` Conflicts  
- Remote tracking: `↑n` Ahead, `↓n` Behind

## Configuration

CCometixLine supports full TOML configuration with custom segments. Configuration is stored at `~/.claude/ccline/config.toml`.

### Initialize Configuration

```bash
# Create default configuration file
ccline --init

# View current configuration
ccline --print

# Validate configuration
ccline --check
```

### Custom Segments

Add custom segments that execute shell commands and display their output:

```toml
# Example: Display git changes count
[[segments]]
id = "git-changes"
enabled = true
command = "git status --porcelain | wc -l | tr -d ' '"
timeout = 2000
on_error = "?"

[segments.icon]
plain = "📝"
nerd_font = "󰄴"

[segments.colors]
icon = { c16 = 11 }
text = { c16 = 11 }

[segments.styles]
text_bold = false

[segments.options]
```

### Custom Segment Properties

- **`id`**: Unique identifier for the segment
- **`command`**: Shell command to execute
- **`timeout`**: Command timeout in milliseconds (default: 2000)
- **`on_error`**: Text to display when command fails
- **`enabled`**: Whether to show the segment
- **`icon`**: Icons for plain and Nerd Font modes
- **`colors`**: Color configuration (icon, text, background)
- **`styles`**: Text styling options

### Example Custom Segments

```toml
# Current time
[[segments]]
id = "current-time"
enabled = true
command = "date +'%H:%M'"
timeout = 1000
on_error = "--:--"

# CPU usage (macOS)
[[segments]]
id = "cpu-usage"
enabled = true
command = "top -l 1 | grep 'CPU usage' | awk '{print $3}' | sed 's/%//'"
timeout = 3000
on_error = "N/A"

# Docker containers
[[segments]]
id = "docker-containers"
enabled = true
command = "docker ps -q | wc -l | tr -d ' '"
timeout = 2000
on_error = "0"

# Battery status (macOS)
[[segments]]
id = "battery"
enabled = true
command = "pmset -g batt | grep -o '[0-9]*%' | head -1"
timeout = 2000
on_error = "?%"
```

## Performance

- **Startup time**: < 50ms (vs ~200ms for TypeScript equivalents)
- **Memory usage**: < 10MB (vs ~25MB for Node.js tools)
- **Binary size**: ~2MB optimized release build

## Requirements

- **Git**: Version 1.5+ (Git 2.22+ recommended for better branch detection)
- **Terminal**: Must support Nerd Fonts for proper icon display
  - Install a [Nerd Font](https://www.nerdfonts.com/) (e.g., FiraCode Nerd Font, JetBrains Mono Nerd Font)
  - Configure your terminal to use the Nerd Font
- **Claude Code**: For statusline integration

## Development

```bash
# Build development version
cargo build

# Run tests
cargo test

# Build optimized release
cargo build --release
```

## Roadmap

- [x] TOML configuration file support ✅
- [x] Custom segments with shell command execution ✅
- [x] TUI configuration interface ✅
- [ ] Advanced custom themes
- [ ] Plugin system for segments
- [ ] Cross-platform binary distribution
- [ ] Segment caching and performance optimization

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## License

This project is licensed under the [MIT License](LICENSE).

## Star History

[![Star History Chart](https://api.star-history.com/svg?repos=Haleclipse/CCometixLine&type=Date)](https://star-history.com/#Haleclipse/CCometixLine&Date)