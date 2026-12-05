# Contribuir a SysDynamincsCraft

Gracias por querer mejorar el proyecto. Esta guía resume el flujo de trabajo y
las convenciones que se usan en el repositorio.

## Antes de empezar

- Busca en los *issues* existentes si el tema ya está reportado.
- Para cambios grandes (nuevos laboratorios, cambios de modelo, rediseños de la
  interfaz), abre un issue primero y describe la idea.
- Para correcciones pequeñas y documentación puedes enviar directamente un
  *pull request*.

## Entorno de desarrollo

```bash
git clone https://github.com/fernandezangjesus2908/SysDynamincsCraft.git
cd SysDynamincsCraft
cargo test
cargo run
```

Requisitos:

- Rust estable (MSRV 1.88; se recomienda la última estable).
- Linux: `pkg-config`, cabeceras de X11/Wayland, `libxkbcommon` y OpenGL.
- Windows: toolchain MSVC de Visual Studio Build Tools.
- Julia es opcional y solo se usa para validación (`julia/`).

## Estilo

- Código Rust formateado con `cargo fmt`.
- Sin advertencias nuevas de `cargo clippy --all-targets -- -D warnings`.
- Los textos de interfaz y la documentación se escriben en español.
- Nombres de variables, tipos y funciones en inglés, siguiendo el código
  existente.
- Los comentarios explican el *porqué* físico o numérico, no lo obvio.

## Estructura de un cambio

1. Crea una rama descriptiva: `feat/menu-inicio`, `fix/trazas-fluido`.
2. Añade o actualiza pruebas cuando cambies un modelo, un límite o una fórmula.
3. Ejecuta las comprobaciones:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   cargo run -- --check
   ```

4. Actualiza `CHANGELOG.md` y la documentación afectada.
5. Abre el *pull request* con una descripción del problema, la solución y cómo
   se ha probado (incluye capturas si cambia la interfaz).

## Añadir un laboratorio nuevo

Los puntos de integración habituales son:

1. `src/systems/mod.rs`: variante de `Lab`, metadatos y nombres de señales.
2. `src/systems/<nuevo>.rs`: modelo en espacio de estados, `refresh`,
   `advance`, presets y etiquetas.
3. `src/app.rs`: campos del sistema, `match` de laboratorio activo, animación y
   arrastre.
4. `src/ui/controls.rs`: controles y tarjeta arrastrable.
5. `src/ui/animation.rs`: dibujo vectorial.
6. `src/ui/dragdrop.rs`: componente arrastrable y validación cruzada.
7. `src/main.rs`: `--lab`, `--check` y ayuda.
8. `julia/validacion.jl` y `docs/MODELOS.md`: validación y modelo matemático.

## Modelos y unidades

- Internamente se usan unidades SI.
- La interfaz convierte a unidades de ingeniería solo para mostrar y editar.
- Todo sistema nuevo debe ser estable con sus valores por defecto, tener una
  función de transferencia calculable y una prueba que lo verifique.

## Licencia

Al contribuir aceptas que tu aportación se distribuya bajo la licencia MIT del
proyecto.
