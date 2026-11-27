# Zed Verilog Extension

Adds Verilog and SystemVerilog support for [Zed](https://zed.dev/).

## Features

- Treesitter based syntax highlighting
- Diagnostics
- Auto-completion
- Hover documentation
- Formatting (format-on-save is disabled by default)

## Installation

1. Open Zed
2. Open the command palette
3. Enter `zed: extensions`
4. Search for `Verilog` using the search bar on the extensions page.
5. Press `Install` and the language servers will automatically be downloaded.

## Language Servers

This extension has five language servers: [Verible](https://github.com/chipsalliance/verible), [Veridian](https://github.com/vivekmalneedi/veridian), [slang-server](https://github.com/hudson-trading/slang-server), [svls](https://github.com/dalance/svls), and [astli](https://github.com/fischeti/astli). **By default, only `slang-server` is enabled**. To enable other language servers, add the following to your settings file:

```jsonc
"languages": {
  "SystemVerilog": {
    "language_servers": ["verible"] // replace with list of language servers to enable
  }
}
```

## Configuration

Configuration for this extension is done in two places. First is by adding "SystemVerilog" your settings file and using the [language settings](https://zed.dev/docs/configuring-zed#languages).

Secondly, you can configure the veridian language server by creating a `veridian.yml` file in your project root and using the settings documented [here](https://github.com/vivekmalneedi/veridian?tab=readme-ov-file#configuration).

> [!NOTE]
> Since this extension doesn't use the verible language server through veridian, verible specific settings in `veridian.yml` will not work.

astli reads the design from an `astli.toml` at the project root if there is one, and finds the files itself otherwise. See the [astli documentation](https://astli.dev/) for its configuration.
It fetches the dependencies a design lacks in the background; to never reach the network, pass it `--offline`:

```jsonc
"lsp": {
  "astli": {
    "binary": { "arguments": ["lsp", "--offline"] }
  }
}
```

> [!NOTE]
> svls requires a `.svls.toml` file at your project root to enable linting.
> Without it, the linter is silently disabled.
> To customize liniting rules, you will also need a `.svlint.toml` file.
> See the [svls documentation](https://github.com/dalance/svls#configuration) for details.

## License

This project is licensed under the [Apache-2.0](http://www.apache.org/licenses/LICENSE-2.0) license or the [MIT](http://opensource.org/licenses/MIT) license, at your option. See [COPYRIGHT](./COPYRIGHT) for more details.
