# The XDG Base Directory specification: where a user's configuration files sit

Findings read in the XDG Base Directory specification, Version 0.8, published on 8 May 2021, online
at <https://specifications.freedesktop.org/basedir/latest/>. They ground the location of
`redact.toml` on Linux and macOS, `config_path` of `path@transcript@src/redact.rs`. Each is read
again at that address. Which of the readings below the redaction takes, and why, is
`design@transcript@user-level-redaction-file`.

## Where to look for configuration when the environment varies `subject:xdg-config-home-when-unset-or-relative`

### The base directory of user configuration

- **What it names, and its default**: "$XDG_CONFIG_HOME defines the base directory relative to
  which user-specific configuration files should be stored. If $XDG_CONFIG_HOME is either not set
  or empty, a default equal to $HOME/.config should be used."

### A relative value

- **It is ignored**: "All paths set in these environment variables must be absolute. If an
  implementation encounters a relative path in any of these variables it should consider the path
  invalid and ignore it." The redaction reads such a value as unset, so the default applies.
