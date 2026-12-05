# Validación Julia

Esta carpeta contiene una implementación de referencia de los modelos lineales
de SysDynamincsCraft. No es necesaria para compilar ni ejecutar la aplicación:
sirve para comprobar de forma independiente que las matrices, las ganancias DC,
la estabilidad y las frecuencias naturales son correctas.

## Requisitos

- Julia 1.9 o superior.
- Solo la biblioteca estándar `LinearAlgebra`.

## Uso

```bash
julia --project=julia julia/validacion.jl
```

La salida muestra el orden, la estabilidad y la ganancia DC de cada modelo.
Si alguna comprobación falla, Julia termina con error.

## Qué se valida

- RLC de una célula: orden 2, estable, ganancia DC 1.
- Masa–resorte de una masa: orden 2, estable, ganancia DC `1/k`.
- Motor DC: orden 2, estable, ganancia DC `kt/(R·b + ke·kt)`.
- Fluido neumático e hidráulico de 1 y 2 etapas: orden 2/4, estable, ganancia
  DC 1.
- Fluido con carga: ganancia DC `R_L/(R + R_L)`.
- Frecuencia natural y amortiguamiento positivos.

## Relación con Rust

Los valores por defecto y las ecuaciones están replicados en
`src/systems/*.rs`. Si cambias un modelo, actualiza también este archivo y
`docs/MODELOS.md`; el flujo de CI puede ejecutar la validación si Julia está
disponible.
