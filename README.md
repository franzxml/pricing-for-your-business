# Pricing for Your Business

An open-source application that helps food businesses manage costs, prices, and menu performance. Each installation is intended for a single business.

## Status

The Laravel Rust prototype includes menu and ingredient management, cost of goods sold, market prices, sales, SAW-based price recommendations, bundles, promotions, a dashboard, and data import and export. Verification of all business rules and comprehensive testing are still in progress; the application is not yet ready for production use. See the [task plan](docs/Task.md) and [test report](docs/Report.md).

## Development

Laravel Rust is still in beta and requires Rust 1.99 or later. See the [official installation guide](https://laravel.com/rust/docs/installation). The example configuration uses SQLite; MySQL 8 is the production target. To set up a new local installation:

```sh
cp .env.example .env
mkdir -p storage/app
cargo run --locked -- key:generate
cargo run --locked -- migrate --force
cargo run --locked -- admin:create
cargo run --locked
```

Enter an administrator username and password interactively; there are no default credentials. Open `http://localhost:8000`. Key generation and migrations were checked against a new SQLite database; browser flows were checked with synthetic data. Before deploying, configure the application securely and review the [security documentation](docs/Security.md). Run `cargo test --locked -- --test-threads=1` for local tests. For MySQL testing, see [testing](docs/Quality.md); do not use a database containing data you need to keep.

## Documentation

[Contributor guide](AGENTS.md) · [Requirements](docs/PRD.md) · [Architecture](docs/Architecture.md) · [Testing](docs/Quality.md)

## License and attribution

Developed by [franzxml](https://github.com/franzxml). The code is available under the [MIT License](LICENSE).
