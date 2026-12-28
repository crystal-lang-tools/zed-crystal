# Crystal for Zed

This extension adds syntax highlighting for Crystal and ECR using [tree-sitter-crystal](https://github.com/crystal-lang-tools/tree-sitter-crystal) and [tree-sitter-ecr](https://github.com/crystal-lang-tools/tree-sitter-ecr).

![Crystal source code in Zed](./assets/image.png)

## Language servers

Zed uses [Crystalline](https://github.com/elbywan/crystalline) by default for Crystal and [ameba-ls](https://github.com/crystal-ameba/ameba-ls) for linting Crystal and ECR. Install Crystalline on `$PATH`. If Zed can’t find `ameba-ls` on `$PATH`, the extension downloads it on macOS and Linux (x64 and arm64) or Windows (x64). It includes Ameba.

For both ameba-ls and Microlite, the extension checks for the latest stable release the first time it needs a managed copy in each session. If you’re offline, it can reuse a cached release. The extension leaves manually installed binaries alone.

To choose your own servers, set `language_servers` for each language in Zed’s `settings.json`. For example, install [Liger](https://github.com/navid-m/liger) on `$PATH`, then use this configuration to run it alongside ameba-ls.

```json
{
  "languages": {
    "Crystal": {
      "language_servers": ["liger", "ameba-ls"]
    }
  }
}
```

Use a recent version of Zed that supports `opt_in_languages`.

### Microlite

[Microlite](https://github.com/nobodywasishere/microlite) is an experimental language server that analyzes your code as you type, even without a Crystal compiler installed.

Microlite is opt-in for both Crystal and ECR. To try it, merge this example into your Zed settings. Omit either language to leave its settings unchanged.

```json
{
  "languages": {
    "Crystal": { "language_servers": ["microlite"] },
    "ECR": { "language_servers": ["microlite"] }
  }
}
```

This replaces the default servers for each language. If you use ameba-ls for linting, list it alongside Microlite with `["microlite", "ameba-ls"]`.

The extension looks for `microlite` on `$PATH` and runs it with `--stdio`. If it can't find the executable, it downloads the latest release on Apple silicon Macs, Linux (x64 and arm64), and Windows (x64).

To show inlay hints in Crystal files and display partially known types as `String | _` instead of `~String`, use these settings.

```json
{
  "languages": {
    "Crystal": {
      "language_servers": ["microlite"],
      "inlay_hints": { "enabled": true }
    }
  },
  "lsp": {
    "microlite": {
      "initialization_options": { "compactUnknowns": false }
    }
  }
}
```

Restart the language server after changing initialization options.

Microlite interprets many macros, including `read_file` and standard ECR templates, without a compiler. For [compiler reflection and external generators](https://github.com/nobodywasishere/microlite/blob/main/docs/reference.md#optional-compiler-reflection), set `lsp.microlite.binary.arguments` to `["--stdio", "--macros"]` in the project’s `.zed/settings.json`. **Only enable this in trusted projects** because it can execute project code.

#### Project entrypoints

If your project has a specific entrypoint, set it in `.microlite.json` at the project root so Microlite knows which file to start from when following `require` statements.

```json
{
  "entrypoints": [
    { "name": "main", "path": "src/main.cr" },
    { "name": "worker", "path": "src/worker.cr" }
  ],
  "activeEntrypoint": "worker"
}
```

This example selects `worker`. Without `activeEntrypoint`, Microlite uses the first entry in the list. If you only have one entrypoint, you can omit `activeEntrypoint` and the second entry. Restart the language server after editing `.microlite.json`.

#### Custom builds

To specify a Microlite executable, set `binary.path` in your Zed user settings:

```json
{
  "lsp": {
    "microlite": {
      "binary": { "path": "/path/to/microlite", "arguments": ["--stdio"] }
    }
  }
}
```

With `path` set, the extension doesn't look on `$PATH` or download a release.

## Formatting

If formatting on save unexpectedly changes or removes code, turn off automatic formatting for Crystal in Zed’s settings **before undoing the edit**. Otherwise, autosave on focus change can format the restored code again when you switch to Settings. Completion and navigation stay available.

```json
{
  "languages": {
    "Crystal": { "format_on_save": "off" }
  }
}
```

To use the Crystal compiler’s formatter instead of the language server’s formatter, configure Zed to run `crystal tool format` as shown below. Try **Format Document** and review the result before removing the `format_on_save` override. This formatter also works with language servers disabled.

```json
{
  "languages": {
    "Crystal": {
      "formatter": {
        "external": { "command": "crystal", "arguments": ["tool", "format", "-"] }
      }
    }
  }
}
```

## Disabling language servers

To keep syntax highlighting and turn off language servers for both languages, use these settings.

```json
{
  "languages": {
    "Crystal": { "enable_language_server": false },
    "ECR": { "enable_language_server": false }
  }
}
```
