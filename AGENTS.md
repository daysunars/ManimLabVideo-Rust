# Guía del repositorio

## Proyecto

Editor de escritorio de escenas Manim implementado en Rust con egui. La integración externa utiliza Manim Community y FFmpeg. Los proyectos se guardan en JSON con extensión `.manimproj`.

## Desarrollo

- Mantén la interfaz y los mensajes de usuario en español.
- Organiza los cambios según los módulos existentes en `src/`.
- Conserva la compatibilidad del formato de proyecto y sus campos desconocidos.
- Mantén la generación de escenas y la ejecución de Manim separadas de la interfaz.
- Añade pruebas para cambios en la normalización, la línea de tiempo y la generación o importación de escenas.
- Ejecuta `cargo fmt --check` y `cargo test --locked` antes de entregar cambios.
- Para verificar el renderizado, con Manim y FFmpeg en PATH, ejecuta `cargo run -- --smoke-render /ruta/al/video.mp4`.
- No incluyas archivos generados, entornos virtuales ni credenciales en los commits.

## Autoría

- Usa la identidad de Git configurada por el propietario del repositorio.
- No añadas firmas automáticas, menciones de asistentes de IA ni trailers `Co-authored-by` de herramientas a los mensajes de commit.
- Conserva la atribución legítima de terceros y los avisos de licencia existentes.
