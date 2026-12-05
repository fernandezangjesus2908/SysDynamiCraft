# Empaquetado para Windows

SysDynamincsCraft se compila para Windows con el objetivo
`x86_64-pc-windows-msvc` usando [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin).
`cargo-xwin` descarga automáticamente las cabeceras y bibliotecas MSVC y no
necesita Visual Studio en Linux.

## Requisitos

- Rust estable con el objetivo añadido:

  ```bash
  rustup target add x86_64-pc-windows-msvc
  cargo install cargo-xwin --locked
  ```

- `clang` y `lld` (el paquete `llvm` en la mayoría de distribuciones).
- Conexión a internet la primera vez, para descargar el SDK de Windows.

## Compilación

```bash
scripts/build-windows.sh
```

El script ejecuta:

```bash
cargo xwin build --release --target x86_64-pc-windows-msvc
```

y copia el resultado a `dist/SysDynamincsCraft-<versión>-windows-x86_64.exe`.

## Notas

- El `.exe` es un binario único; las fuentes están incrustadas.
- No requiere Visual C++ Redistributable más allá de lo que ya incluye Windows
  10/11.
- Para ejecutarlo en Linux se puede usar Wine, pero no es un requisito del
  proyecto.
- La compilación cruzada no firma el binario. Si se distribuye fuera de GitHub
  Releases, conviene firmarlo con un certificado de código.
