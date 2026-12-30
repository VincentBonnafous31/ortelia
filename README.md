# Ortelia

Ortelia is a lightweight, fast desktop tool (Windows, Linux) for building data applications **without code**.
A domain engineer describes a data model (inspired by Ecore), the data sources, the window layout and the views
(table, tree, form); Ortelia runs the result. Specific features, such as custom file importers or computation
algorithms, will be added as plugins.

Ortelia is written in Rust.

> **Status:** early development. The design mode builds a complete application from an empty folder: data model,
> labels in several languages, icons, tables, trees, forms, actions and menus. Charts, maps, plugins and sources other
> than JSON files are still to come.

## Try it

Rust is needed; its version is set by [`rust-toolchain.toml`](rust-toolchain.toml).

```bash
cargo run --release -p ortelia -- examples/annuaire            # an example application: a directory of people
cargo run --release -p ortelia -- --design my-application      # a new application, in an existing empty folder
```

Every run of the CI on `main` also gives the executables for Windows and Linux, as artifacts.

## Documentation

The documentation is written in French:

- [building an application](docs/guide-utilisation.md), with a complete walkthrough;
- [architecture](docs/architecture.md);
- [development](docs/developpement.md): build, test, measure;
- [roadmap](docs/feuille-de-route.md) and [history](docs/historique.md).

The expected behaviour is specified in [`openspec/specs/`](openspec/specs/). The rules for contributors and coding agents
are in [`AGENTS.md`](AGENTS.md).

The name pays tribute to Abraham Ortelius, who published the first modern atlas in 1570: many maps brought
together into one coherent work, as Ortelia brings many views together around one model.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The library of icons built into Ortelia comes from [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons)
(Copyright (c) 2020 Microsoft Corporation, MIT license), from
[Material Design Icons](https://github.com/Templarian/MaterialDesign) (Pictogrammers, Apache License 2.0), and from drawings
made for Ortelia; see [`NOTICE.txt`](crates/ortelia-service/builtin/icons/NOTICE.txt).

The bold font of the interface is Ubuntu Bold (Copyright 2011 Canonical Ltd), under the
[Ubuntu Font Licence 1.0](crates/ortelia-ui-egui/fonts/UFL.txt).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you,
as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
