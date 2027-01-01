# ManimLabVideo Rust

Editor de escritorio de escenas Manim escrito en Rust con egui. Deriva de [ManimLabVideo](https://github.com/DammerungEthan/ManimLabVideo), bajo licencia MIT. El código original permanece intacto.

## Requisitos

- Rust estable y Cargo.
- Linux o Windows con entorno gráfico.
- Para ejecutar escenas y exportar MP4, `manim` y `ffmpeg` disponibles en PATH. Manim Community utiliza Python y sus dependencias del sistema. Las ecuaciones renderizadas con MathTex también requieren una instalación de LaTeX compatible con Manim.

## Ejecutar

```bash
cargo run --release
```

Para comprobar las pruebas y el renderizado de ejemplo

```bash
cargo test
cargo run -- --smoke-render /ruta/al/video.mp4
```

El segundo comando requiere Manim y FFmpeg. En Windows utiliza una ruta válida para ese sistema.

## Uso

- Agrega texto, ecuaciones, gráficas, tablas y figuras desde **Agregar elemento**.
- Selecciona elementos en el lienzo, la lista o la línea de tiempo. Arrastra en el lienzo para moverlos. El inspector permite ajustar tiempos, color, escala, rotación, tipografía y animaciones.
- En la línea de tiempo puedes mover y redimensionar clips, dividirlos con Trim, gestionar pistas y ajustar el zoom. El transporte permite reproducir y buscar posiciones.
- Abre y guarda proyectos JSON con extensión `.manimproj`. Los formatos YouTube y vertical cambian la resolución de salida.
- La pestaña Código Manim permite editar y ejecutar escenas Python con el motor externo. La sincronización reconoce declaraciones sencillas y llamadas básicas a add, play, wait y remove. El código personalizado se conserva al editar el lienzo. Para reemplazarlo por el código del lienzo, usa **Regenerar código**.
- **Exportar MP4** ejecuta la escena con Manim o copia el resultado del último render. El render se puede cancelar.

## Alcance de la migración

La aplicación, la interfaz y la gestión de proyectos están implementadas en Rust. La integración con Manim conserva el código de escena Python que requiere ese motor. La vista vectorial aproxima la representación de Manim. Las ecuaciones se muestran como texto en el lienzo y se renderizan con MathTex al ejecutar la escena.

La importación de código arbitrario y la sincronización bidireccional completa de modificaciones personalizadas tienen cobertura parcial. Las declaraciones complejas, animaciones personalizadas y estructuras Python dinámicas se pueden ejecutar con Manim, pero pueden no convertirse en objetos editables. La vista previa gráfica y la salida de Manim pueden diferir en tipografía, geometría y transiciones.

## Licencia

MIT. Consulta LICENSE para los avisos originales.
