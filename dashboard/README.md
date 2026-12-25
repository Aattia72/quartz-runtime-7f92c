# HPFN dashboard

Build from `dashboard/` with Node 24. The results step reads the benchmark CSVs in `../results/` and the matching JSON files in `../data/train/`.

```sh
npm install
npm run results
npm run build
```

Vite replaces the generated `web/` directory. Run the server from the repository root and open http://127.0.0.1:8080.

```sh
cargo run --release --bin hpfn-server -- --bind 127.0.0.1:8080
```

For the demo, run `demo.cmd` from the repository root. It starts the server, opens the browser and stops the server on Ctrl+C. Run `demo.cmd -Smoke` (or `npm run smoke` against a running server) for the end-to-end check.

For an offline demo, bundle `hpfn-server.exe` from `target/release/` with `web/` and `data/train/`. Start the executable with the repository root (or equivalent bundle root) as the working directory. Use `--data <dir>` to select another dataset directory. Fonts and benchmark summaries are bundled in `web/`.
