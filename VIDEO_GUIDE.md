# Guion del video de entrega (60–90 segundos)

Graba en `1080p / 30 fps`, con el audio del sistema habilitado y sin cortar el HUD. Esta toma
corta demuestra la rubrica completa:

1. **0:00–0:08 — Bienvenida.** Muestra el titulo y cambia entre los tres niveles. Si usaras
   una pista local de Taylor Swift, deja visible la etiqueta en la parte inferior.
2. **0:08–0:20 — Entrada.** Abre una boveda. Senala verbalmente `31 × 31`, el contador de FPS,
   el minimapa superpuesto y las paredes con materiales diferentes.
3. **0:20–0:36 — Camara y colisiones.** Avanza, retrocede, rota con el mouse y empuja al
   jugador directamente contra una pared y una esquina para demostrar que no la atraviesa.
4. **0:36–0:50 — Audio y animacion.** Acercate a un prisma/fuego fatuo, muestra su movimiento
   y recoge el prisma para oir el efecto. Presiona `M` y `N` brevemente si deseas evidenciar
   los toggles.
5. **0:50–1:04 — Control.** Muestra fisicamente el gamepad, mueve ambos sticks y deja visible
   `CONTROL CONECTADO` en la parte inferior.
6. **1:04–1:16 — Victoria.** Recoge los prismas restantes, alcanza el portal verde y deja la
   pantalla de exito durante unos segundos.
7. **1:16–1:25 — Hardware.** Para el puntaje subjetivo, abre la toma mostrando que el HDMI y
   el control estan conectados a una Raspberry Pi 4/5, no a una laptop.

## Checklist antes de grabar

- Ejecuta `cargo run --release`, no el build de depuracion.
- Asegura que `FPS` se mantenga en verde (15 o mas).
- Verifica que se escuchen musica, pasos, recoleccion y victoria.
- Usa un nivel distinto del ejemplo presentado en clase.
- Evita que notificaciones personales aparezcan en pantalla.
- Si alojas el video en Drive, habilita acceso de lectura mediante enlace.
- Pega el enlace final en el README y tambien en la plataforma del curso.
