# Crystal for Zed

This extension adds syntax highlighting for Crystal and ECR using [tree-sitter-crystal](https://github.com/crystal-lang-tools/tree-sitter-crystal) and [tree-sitter-ecr](https://github.com/crystal-lang-tools/tree-sitter-ecr).

![Crystal source code in Zed](./assets/image.png)

## Language servers

Zed uses Microlite for language features and ameba-ls for linting by default in both Crystal and ECR. The extension looks for both executables on `$PATH` and downloads missing ones on supported platforms. The ameba-ls package includes Ameba.

| Server ID | Languages | Command | Automatic downloads |
| --- | --- | --- | --- |
| [`ameba-ls`](https://github.com/crystal-ameba/ameba-ls) | Crystal, ECR | `ameba-ls` | macOS and Linux (arm64, x64), Windows x64 |
| `clear-ls` | Crystal | `clear-ls lsp` | None |
| [`crystalline`](https://github.com/elbywan/crystalline) | Crystal | `crystalline` | None |
| [`crystalino`](https://github.com/renich/crystalino) | Crystal | `crystalino --stdio` | None |
| [`liger`](https://github.com/navid-m/liger) | Crystal | `liger` | None |
| [`marmennill`](https://github.com/marmenlind/marmennill) | Crystal | `marmennill --stdio` | Apple silicon, Linux x64, Windows x64 |
| [`microlite`](https://github.com/nobodywasishere/microlite) | Crystal, ECR | `microlite --stdio` | Apple silicon, Linux (arm64, x64), Windows x64 |
| [`opal`](https://github.com/TunkShif/opal-ls) | Crystal | `opal lsp` | Apple silicon, Linux (arm64, x64) |

The extension prefers executables on `$PATH`. If your platform has no automatic download, install the server there yourself. Otherwise, the first time the extension needs a managed copy in a session, it checks for the latest stable release. It can reuse a cached release offline.

Opal was previously called clear-ls. Choose `clear-ls` if you still use that executable.

### Choose language servers

Set `language_servers` in Zed’s `settings.json` for each language you want to change. Each list replaces the defaults for that language. Include `ameba-ls` to keep linting enabled.

Older versions of Zed ignore `opt_in_languages` and can request every registered server. On those versions, set explicit lists for both languages to avoid extra startup attempts. Use `["microlite", "ameba-ls"]` for both Crystal and ECR to match the defaults above.

To keep using Crystalline in place of Microlite, install `crystalline` on `$PATH` and use the following settings. This keeps linting enabled and leaves ECR unchanged. Omit `"..."` so Zed runs only the servers listed here.

```json
{
  "languages": {
    "Crystal": {
      "language_servers": ["crystalline", "ameba-ls"]
    }
  }
}
```

### Server settings

#### Marmennill, Opal, clear-ls and Crystalino

For these four servers, also set `lsp.<server ID>.binary.arguments` in your Zed user settings. This prevents older Zed versions from downloading or launching them just because they are registered. Use `["lsp"]` for Opal and clear-ls, or `["--stdio"]` for Marmennill and Crystalino.

Marmennill and Opal can invoke the Crystal compiler, which can execute project code during macro expansion. Only enable compilation in trusted projects. This example selects Marmennill with compilation disabled.

```json
{
  "languages": {
    "Crystal": {
      "language_servers": ["marmennill", "ameba-ls"]
    }
  },
  "lsp": {
    "marmennill": {
      "binary": {
        "arguments": ["--stdio", "--no-compile"]
      }
    }
  }
}
```

#### Microlite

[Microlite](https://github.com/nobodywasishere/microlite) is an experimental language server that analyzes your code as you type, even without a Crystal compiler installed.

To show inlay hints in Crystal files and display partially known types as `String | _` instead of `~String`, use these settings.

```json
{
  "languages": {
    "Crystal": {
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

##### Project entrypoints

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

### Custom executables

Set `binary.path` under the server ID in your Zed user settings. For example, to use a local build of Microlite, specify its path and startup arguments.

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
