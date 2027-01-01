# ManimLabVideo Rust

**Editor de escritorio para componer escenas [Manim](https://www.manim.community/) sin escribir todo el código a mano.** Hecho en Rust con [egui](https://github.com/emilk/egui): colocas elementos en un lienzo, los ordenas en una línea de tiempo y exportas un MP4.

![Ventana principal: biblioteca de elementos, lienzo, capas y línea de tiempo](docs/capturas/principal.png)

Deriva de [ManimLabVideo](https://github.com/DammerungEthan/ManimLabVideo), bajo licencia MIT. El código original permanece intacto.

## Contenido

- [Lo principal](#lo-principal)
- [Instalación](#instalación)
- [Primer video en un minuto](#primer-video-en-un-minuto)
- [La interfaz](#la-interfaz)
- [Atajos de teclado](#atajos-de-teclado)
- [Accesibilidad](#accesibilidad)
- [Desarrollo](#desarrollo)
- [Limitaciones](#limitaciones)

## Lo principal

- **12 elementos a un clic:** texto, ecuación, función, ejes, tabla, punto, recta, flecha, vector, círculo, elipse y triángulo.
- **Edición directa:** arrastra, escala y rota en el lienzo; los cambios del inspector se ven al instante.
- **Línea de tiempo:** mueve, redimensiona y divide bloques; gestiona pistas y zoom.
- **Render real con Manim** dentro de la aplicación, con opción de cancelar.
- **Código Manim editable**, con sincronización básica de vuelta al lienzo.
- **Formatos** YouTube 16:9 y vertical 9:16.
- **Paleta de comandos** (`Ctrl+K`) y tres temas.

## Instalación

### Requisitos

| Para | Necesitas |
| --- | --- |
| Compilar y usar el editor | Rust estable y Cargo, en Linux o Windows con entorno gráfico |
| Renderizar y exportar MP4 | `manim` (Community) y `ffmpeg` en el `PATH` |
| Ecuaciones (`MathTex`) | Una instalación de LaTeX compatible con Manim |

### Ejecutar

```bash
git clone https://github.com/daysunars/ManimLabVideo-Rust.git
cd ManimLabVideo-Rust
cargo run --release
```

## Primer video en un minuto

1. Pulsa **Ecuación** en la biblioteca de la izquierda. Se inserta donde está el cabezal.
2. Arrástrala en el lienzo y escribe tu LaTeX en **Propiedades**.
3. Ajusta cuándo aparece moviendo su bloque en la línea de tiempo.
4. Pulsa **Renderizar** (`Ctrl+R`) para ver el resultado de Manim.
5. Pulsa **Exportar MP4** (`Ctrl+E`).

![Resultado de un render de Manim dentro del editor](docs/capturas/render.png)

## La interfaz

| Zona | Para qué sirve |
| --- | --- |
| **Barra superior** | Archivo, vista, formato, deshacer, buscar comandos y exportar |
| **Agregar** (izquierda) | Biblioteca de elementos |
| **Lienzo / Código Manim** (centro) | Vista previa editable o el código Python de la escena |
| **Capas y propiedades** (derecha) | Mostrar u ocultar, duplicar, eliminar y ajustar cada elemento |
| **Línea de tiempo** (abajo) | Reproducción, bloques y pistas |

### Paleta de comandos

Pulsa `Ctrl+K`, escribe parte del nombre (no importan las tildes) y confirma con `Intro`.

![Paleta de comandos filtrando las órdenes para agregar elementos](docs/capturas/paleta.png)

### Código Manim

![Editor del código Python generado](docs/capturas/codigo.png)

El código personalizado se conserva aunque edites el lienzo. **Regenerar código** lo sustituye por el que corresponde al lienzo.

### Temas

Cambia el tema en **Vista → Tema**. La elección se recuerda.

| Claro | Alto contraste |
| --- | --- |
| ![Tema claro](docs/capturas/claro.png) | ![Tema de alto contraste](docs/capturas/contraste.png) |

## Atajos de teclado

Pulsa `F1` para verlos dentro de la aplicación.

![Ayuda de atajos de teclado](docs/capturas/atajos.png)

| Acción | Atajo |
| --- | --- |
| Paleta de comandos | `Ctrl+K` |
| Nuevo / abrir / guardar | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` |
| Renderizar / exportar MP4 | `Ctrl+R` / `Ctrl+E` |
| Deshacer / rehacer | `Ctrl+Z` / `Ctrl+Y` o `Ctrl+Mayús+Z` |
| Duplicar / eliminar | `Ctrl+D` / `Supr` |
| Reproducir o pausar | `Espacio` |
| Fotograma anterior / siguiente | `←` / `→` |
| Un segundo atrás / adelante | `Mayús+←` / `Mayús+→` |
| Inicio / final | `Inicio` / `Fin` |
| Dividir en el cabezal | `S` |
| Zoom de la línea de tiempo | `-` / `+` |
| Quitar la selección | `Esc` |
| Tamaño de la interfaz | `Ctrl+-` / `Ctrl++` |

Las teclas sueltas no actúan mientras escribes en un campo.

## Accesibilidad

- El contraste del texto en los tres temas cumple WCAG AA (4,5:1) y se comprueba con pruebas automáticas.
- La selección se marca con barra o borde, no solo con color.
- Los controles propios declaran su nombre mediante [AccessKit](https://accesskit.dev/) para lectores de pantalla.
- `Tab` recorre los controles y el foco se ve con un borde.
- La interfaz se puede ampliar o reducir.

Todavía no se ha probado con un lector de pantalla real. Mover y rotar elementos en el lienzo requiere ratón.

## Desarrollo

```bash
cargo test
cargo run -- --smoke-render /ruta/al/video.mp4   # requiere Manim y FFmpeg
```

```text
src/
├── main.rs       Estado del editor e historial
├── actions.rs    Comandos y atajos
├── theme.rs      Temas y contraste
├── icons.rs      Iconos vectoriales
├── widgets.rs    Controles propios
├── ui/           Barra, biblioteca, lienzo, inspector, línea de tiempo y ventanas
├── canvas.rs     Dibujo de la vista previa
├── model.rs      Proyecto y archivo .manimproj
├── scene.rs      Generación e importación de código Manim
└── render.rs     Ejecución de Manim y FFmpeg
```

## Limitaciones

La vista vectorial aproxima la representación de Manim: tipografía, geometría y transiciones pueden diferir. Las ecuaciones se muestran como texto en el lienzo y se componen con `MathTex` al renderizar.

La importación de código arbitrario y la sincronización bidireccional tienen cobertura parcial. Las declaraciones complejas, animaciones personalizadas y estructuras dinámicas de Python se pueden ejecutar con Manim, pero pueden no convertirse en objetos editables.

## Licencia

MIT. Consulta [LICENSE](LICENSE) para los avisos originales.
