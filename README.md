# rcm-reg

Toggle the Windows right-click context menu between **Windows 11** (modern "Show more options")
and **Windows 10** (classic full menu) styles via the registry.

## CLI

```sh
# Install
cargo install rcm-reg

# Check current style
rcm-reg status

# Switch to classic (Win10) menu
rcm-reg classic --restart

# Switch back to modern (Win11) menu
rcm-reg modern --restart

# Toggle between them
rcm-reg toggle -r
```

## Library

```rust
use rcm_reg::MenuStyle;

// Switch to classic
MenuStyle::Classic.set()?;

// Check what's active
assert!(MenuStyle::Classic.is_enabled());

// Toggle
let next = MenuStyle::current().toggled();
next.set()?;
```

## License

MIT
