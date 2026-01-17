# Pedal Practice

A Rust application that helps sim racers practice pedal input mechanics to refine their race craft. Through multiple mini games, throttle, brake and wheel controls, users will increase there consistency on track. Supports stats tracking for users to track their improvements

## Usage

Run the application:

```bash
cargo run
```

## Development

### Cargo Watch

This project is set up to use `cargo-watch` for automatic rebuilding on file changes.

**Quick start:**

```bash
cargo watch --clear --exec run
```

**Common cargo-watch commands:**

- `cargo watch` - Runs `cargo check` on changes (default)
- `cargo watch --exec run` - Runs the application on changes
- `cargo watch --clear --exec run` - Clears screen and runs on changes
- `cargo watch --exec test` - Runs tests on changes
- `cargo watch -x check -x test` - Runs check then test on changes
