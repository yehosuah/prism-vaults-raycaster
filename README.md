# Prism Vaults — Ray Caster

Proyecto de Graficas por Computadora: un ray caster escrito en Rust que renderiza un
laberinto 3D completo, jugable y con colisiones. No usa un motor 3D; la escena se calcula
columna por columna con el algoritmo DDA y se dibuja en un framebuffer de software.

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![Estado](https://img.shields.io/badge/estado-listo-brightgreen)

![Gameplay de Prism Vaults](docs/gameplay.png)

**[Ver video de demostracion (20.5 s)](demo/prism-vaults-demo.m4v)**

**Repositorio de entrega:** https://github.com/yehosuah/prism-vaults-raycaster

## Ejecutar

Requiere una instalacion reciente de Rust. Desde esta carpeta:

```bash
cargo run --release
```

La primera compilacion descarga `macroquad` y `gilrs`. La version `--release` es la indicada
para la demostracion y para Raspberry Pi.

## Objetivo y controles

Selecciona una de las tres bovedas, recupera sus tres prismas animados y llega al portal.
El portal aparece rojo en el minimapa mientras este bloqueado y verde al quedar habilitado.

| Accion | Teclado y mouse | Control (Xbox/PlayStation generico) |
|---|---|---|
| Avanzar / retroceder | `W/S` o flechas verticales | Stick izquierdo vertical |
| Movimiento lateral | `A/D` | Stick izquierdo horizontal |
| Rotar | Mouse, `Q/E` o flechas horizontales | Stick derecho horizontal |
| Elegir / confirmar | Flechas + `Enter` | D-pad + boton sur (`A/X`) |
| Pausa | `Esc` | `Start/B` |
| Volver al selector | `Tab` | — |
| Reiniciar | `R` | — |
| Musica / efectos | `M` / `N` | — |

Las colisiones usan un cuerpo circular de ocho puntos, movimiento subdividido y resolucion
separada por ejes. Esto evita atravesar esquinas o paredes incluso durante una caida puntual
de FPS.

## Verificacion

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Los tests verifican dimensiones, bordes cerrados, conectividad hasta el portal, presencia de
los ocho materiales y cantidad de prismas.

## Video y entrega

Consulta [VIDEO_GUIDE.md](VIDEO_GUIDE.md) para una toma corta que demuestra cada punto sin
olvidar el FPS ni la colision. Para publicar:

El proyecto tambien incluye un recorrido automatico pensado solamente para obtener una toma
reproducible (el modo de evaluacion normal permanece manual):

```bash
PRISM_AUTODEMO=1 cargo run --release
```

El video comprimido ya esta incluido en `demo/prism-vaults-demo.m4v`. No subas la pista
comercial: el `.gitignore` la mantiene local aunque se use durante la presentacion.

## Estructura

```text
src/main.rs       estado, controles, UI, colisiones y flujo jugable
src/raycast.rs    ray casting DDA, materiales, sprites y efectos de imagen
src/levels.rs     generacion determinista, temas y validacion de laberintos
src/input.rs      soporte de controles
src/audio.rs      musica, efectos y deteccion de pista local
assets/audio/     audio original generado para el proyecto
tools/            generador reproducible de audio
```

El tema `Prism Theme` y todos los efectos sintetizados en `tools/generate_audio.py` se dedican
al dominio publico bajo CC0. El codigo fuente se distribuye bajo la licencia MIT.
