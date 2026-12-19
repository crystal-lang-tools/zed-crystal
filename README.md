# Crystal Lang Support for Zed

Uses the Crystal lang tree-sitter found at [crystal-lang-tools/tree-sitter-crystal](https://github.com/crystal-lang-tools/tree-sitter-crystal),
which is mostly complete, and can parse the majority of Crystal's own source code without errors.

The extension supports [Crystalline](https://github.com/elbywan/crystalline), [ameba-ls](https://github.com/crystal-lang-tools/ameba-ls), [liger](https://github.com/navid-m/liger), and [Microlite](https://github.com/nobodywasishere/microlite). Install the servers you want on `$PATH`. The extension runs `microlite --stdio` for both Crystal and ECR files.

![](./assets/image.png)

## Extension Settings

To use the Crystal formatter directly instead of using the language server for formatting—for example, if a language server isn't available—copy the following into Zed's settings file:

```json
"languages": {
  "Crystal": {
    "formatter": {
      "external": {
        "command": "crystal",
        "arguments": [
          "tool",
          "format",
          "-"
        ]
      }
    }
  }
}
```

To use only Microlite for Crystal files, add this to Zed's settings:

```json
"languages": {
  "Crystal": {
    "language_servers": ["microlite"]
  }
}
```

To disable all language servers for Crystal files:

```json
"languages": {
  "Crystal": {
    "enable_language_server": false
  }
}
```
