# Instrucciones para agentes de IA

Este repositorio lo trabajan varias IAs en sesiones separadas y sin memoria
compartida. La única memoria persistente entre sesiones es
[`docs/BITACORA_IA.md`](docs/BITACORA_IA.md): cada agente debe escribir ahí lo
que hizo para que el siguiente pueda continuar sin releer toda la conversación.

## Regla obligatoria: deja rastro

Antes de terminar cualquier sesión en la que hayas leído, ejecutado o modificado
algo del repositorio, añade una entrada a `docs/BITACORA_IA.md`. No importa si el
trabajo quedó a medias: en ese caso, dilo y explica exactamente dónde se
detuvo.

Si `docs/BITACORA_IA.md` no existe, créalo con una cabecera como:

```markdown
# Bitácora de agentes de IA

Registro cronológico de sesiones. La entrada más reciente va arriba.
Instrucciones para agentes: `AGENTS.md`.
```

## Formato de la entrada

Copia esta plantilla y rellénala. Omite secciones vacías si no aportan nada.

```markdown
## AAAA-MM-DD · <título corto del trabajo>

**Agente:** <modelo/herramienta>
**Estado:** completado | parcial | bloqueado
**Versión:** <versión del proyecto o "sin cambios">
**Resumen:** una o dos frases.

### Objetivo
### Cambios
- `ruta/al/archivo`: qué se cambió y por qué.
### Comandos y resultados
- `cargo check --all-targets` → compila sin errores.
### Decisiones
- Se eligió X en lugar de Y porque…
### Pendiente / siguiente paso
1. …
### Bloqueos
- …
```

## Reglas de la bitácora

1. **La entrada más reciente va arriba**, justo debajo de la cabecera.
2. **No borres ni reescribas entradas anteriores.** Si algo era incorrecto,
   añade una nota de corrección en una entrada nueva.
3. **Registra también los intentos fallidos**: qué probaste, qué error dio y
   por qué lo descartaste. Evita que el siguiente agente repita el trabajo.
4. **Sé preciso con el estado**: no pongas `completado` si no volviste a
   ejecutar las pruebas después de tus últimos cambios. Usa `parcial` y di qué
   falta.
5. **Incluye comandos y resultados verificables** (build, tests, capturas
   revisadas). Si una prueba falla, resume la salida exacta del error.
6. **Nada de secretos**: no escribas tokens, contraseñas, claves API ni datos
   personales. Rutas del equipo solo si son imprescindibles.
7. **Refleja el estado de git**: si dejaste cambios sin commitear, dilo y
   indica sobre qué commit quedaron.
8. **La bitácora no sustituye al `CHANGELOG.md`**: el changelog es para
   usuarios; la bitácora es para agentes y mantenedores.
9. Escribe en español, de forma breve pero completa. Otro modelo debe poder
   continuar leyendo solo tu entrada.

## Checklist antes de cerrar la sesión

- [ ] ¿Compila lo que toqué? (`cargo build` o equivalente)
- [ ] ¿Ejecuté las pruebas relevantes y anoté el resultado?
- [ ] ¿Actualicé `docs/BITACORA_IA.md` con estado real y siguiente paso?
- [ ] ¿Revisé `git status --short` y anoté qué quedó sin commitear?
- [ ] ¿Evité incluir secretos o datos personales?
