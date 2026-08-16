# Prism Vaults — Ray Caster

Proyecto 3 de Graficas por Computadora: un ray caster escrito en Rust que renderiza un
laberinto 3D completo, jugable y con colisiones. No usa un motor 3D; la escena se calcula
columna por columna con el algoritmo DDA y se dibuja en un framebuffer de software.

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![Estado](https://img.shields.io/badge/estado-listo-brightgreen)

![Gameplay de Prism Vaults](docs/gameplay.png)

**[Ver video de demostracion (20.5 s)](demo/prism-vaults-demo.m4v)**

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

## Rubrica cubierta

| Criterio | Implementacion |
|---|---|
| Laberinto diferente y grande | Tres laberintos deterministas distintos de `31 × 31`, cerrados y comprobados por tests |
| Paredes diferentes | Ocho materiales procedurales: ladrillo, marmol, madera, turquesa, amatista, azulejo, lava y runas |
| Estetica | Tres temas, niebla, sombreado, cielo, piso, vignette, scanlines, HUD y portales luminosos |
| ≥15 FPS desplegados | Framebuffer interno de `400 × 225`, compilacion optimizada y contador visible |
| Camara | Avance, retroceso, strafe y rotacion por teclado |
| Rotacion horizontal con mouse | Mouse capturado durante el juego; sensibilidad horizontal |
| Minimap | Overlay en la esquina superior derecha con jugador, direccion, prismas y portal |
| Musica de fondo | Tema original CC0 incluido y reproducido en loop |
| Taylor Swift | Carga automatica de una pista local del alumno; instrucciones abajo |
| Efectos de sonido | Pasos, seleccion, recoleccion y victoria sintetizados para el proyecto |
| Sprite animada | Prismas flotantes, fuegos fatuos y portal con pulso/remolino |
| Bienvenida | Portada animada con instrucciones y estado de control/audio |
| Multiples niveles | Selector de tres bovedas, cada una con semilla y paleta propia |
| Exito | Pantalla de victoria con tiempo y prismas al completar el objetivo |
| Control | Soporte de gamepads mediante `gilrs`, con deadzone y deteccion en pantalla |
| Hardware no tradicional | Perfil y guia de ejecucion nativa para Raspberry Pi 4/5 |

## Bonificacion de musica de Taylor Swift

Una grabacion comercial no se puede redistribuir legalmente en un repositorio publico. Si
posees una pista y su uso para la demostracion esta permitido, conviertela a OGG o WAV y
guardala con uno de estos nombres:

```text
assets/music/taylor_swift.ogg
assets/music/taylor_swift.wav
```

Ambos archivos estan excluidos por `.gitignore`. Al iniciar, la portada dira
`Taylor Swift (archivo local, no redistribuido)` y esa pista reemplazara automaticamente el
tema incluido. Un ejemplo de conversion con `ffmpeg` es:

```bash
mkdir -p assets/music
ffmpeg -i "/ruta/a/tu-pista-adquirida.m4a" -ac 1 -ar 22050 assets/music/taylor_swift.ogg
```

## Raspberry Pi 4/5

Este es el camino mas directo para optar al criterio de hardware distinto a una computadora
tradicional. Raspberry Pi OS de 64 bits es recomendado.

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libudev-dev libasound2-dev \
  libx11-dev libxi-dev libgl1-mesa-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
cargo run --release
```

Conecta la Pi por HDMI, enlaza un control USB/Bluetooth y graba una toma donde se vean la Pi,
el control y la pantalla. El contador debe permanecer visible. La resolucion interna baja
permite conservar un framerate fluido aun cuando la salida HDMI sea 1080p.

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

```bash
git init
git add .
git commit -m "feat: complete Prism Vaults ray caster"
git branch -M main
git remote add origin https://github.com/TU_USUARIO/prism-vaults-raycaster.git
git push -u origin main
```

No subas la pista comercial. Sube el video a YouTube/Drive y agrega su enlace al inicio de
este README antes de entregar.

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
