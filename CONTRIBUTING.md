# Contributing to Open3DS Maker

Thanks for your interest in contributing! Open3DS Maker is a free and open-source project built in the open.

## Code of Conduct

By participating, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

## How Can I Contribute?

- **Report bugs** — Open a GitHub Issue with reproduction steps, OS, project file, and build log
- **Suggest features** — Open a GitHub Issue describing the use case
- **Improve documentation** — Docs live in `docs/`
- **Submit code** — Pull requests are welcome

## Development Setup

1. Fork and clone the repository
2. Install dependencies: `npm install` (frontend) and `cargo build` (Rust backend)
3. Run the desktop app: `npm run tauri dev`
4. Run tests: `npm test` and `cargo test`

## Pull Request Process

1. Create a feature branch from `main`
2. Make your changes with clear, focused commits
3. Ensure tests pass and code is formatted
4. Open a pull request with a description of the change
5. A maintainer will review your PR

## Project Structure

```
├── src/            # React + TypeScript frontend
├── src-tauri/      # Rust backend (Tauri commands, build logic)
├── docs/           # Documentation
├── examples/       # Example projects
└── project-format/ # JSON schema for .o3dsproj files
```

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
