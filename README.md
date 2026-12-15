# alsa-sys

Rust raw FFI bindings for ALSA.

To avoid too long build times, the finished binding is committed into this
repository. If you would prefer to generate the bindings at build time, there
is a `use-bindings` feature to do so.

## Installing build dependencies

### Debian/Ubuntu/Mint

```
sudo apt install libasound2-dev
```

### Fedora/Centos

```
dnf install alsa-lib-devel
```

## Regenerating bindings

To regenerate the bindings yourself, run `regenerate_bindings.sh`. This
will generate the bindings in the build script, and run the
`regenerate_bindings` binary, which copies the generated bindings into
`src/`.

## The `dlopen` feature

With `dlopen`, the crate links no library. The first call opens
`libasound.so.2` with `dlopen`, and each function looks its symbol up on its
first call, so a program built this way starts on a system without ALSA.
`alsa_sys::is_available()` answers whether the library loaded; every ALSA
function panics where it is `false`, so a caller asks it first. A variadic
function (`snd_output_printf`, `snd_input_scanf`, `snd_config_searchv`) takes
its fixed arguments. Without the feature, `is_available()` is always `true`.
