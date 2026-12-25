![LetraSync](assets/banner.png)

# LetraSync v2

Servidor local para sincronizar la letra de un audio y exportar subtítulos en **SRT**, **ASS**, **ASS karaoke** y **VTT**.

- Sin cuentas.
- Sin internet: todo ocurre en tu equipo.
- El audio no se sube a ningún sitio; el navegador lo lee directamente del archivo y el servidor solo genera los archivos de texto.

## Capturas de uso

Página principal: audio con forma de onda, letra con traducción al darija y vista previa vertical 9:16 con la frase actual en grande.

![Página principal con onda, letra y vista previa](docs/capturas/01-marcado.png)

Modo palabra a palabra: cada palabra tiene su tiempo, ajuste fino de la marca seleccionada y desplazamiento global.

![Modo palabra a palabra y ajuste fino](docs/capturas/02-marcas.png)

Onda con zoom (x4): la regla de tiempo, las marcas de frase (verde), las de palabra (ámbar) y el cabezal.

![Forma de onda con zoom](docs/capturas/04-onda-zoom-x4.png)

Las capturas son de la app real en Chromium, con un audio de prueba generado para la ocasión.

## Requisitos

- [Rust](https://www.rust-lang.org/) (probado con la versión 1.100).
- Un navegador moderno (Chrome, Edge, Firefox o Safari).

## Cómo se ejecuta

```bash
cd LetraSync
cargo run --release
```

Abre <http://127.0.0.1:3000> en el navegador.

Para usar otro puerto:

```bash
PORT=8080 cargo run --release
```

En PowerShell:

```powershell
$env:PORT = "8080"; cargo run --release
```

## Cómo se usa

1. **Carga el audio** con el selector o arrastrándolo sobre la zona de carga. Se acepta cualquier formato que entienda tu navegador (MP3, WAV, OGG, M4A…).
2. **Escribe la letra**: una frase por línea. En el segundo cuadro escribe la **traducción al darija** en la misma línea que le corresponda (opcional).
3. **Elige el modo de marcado**: *Por frase* o *Palabra a palabra*.
4. **Marca**: pulsa **Empezar** (o la barra espaciadora) y, mientras suena el audio, pulsa **Espacio** al inicio de cada frase o palabra.
5. **Ajusta**: haz clic en una frase o en una palabra de la lista y muévete con las flechas, o escribe un **desplazamiento global** en milisegundos.
6. **Exporta** SRT, ASS, ASS karaoke, VTT o el proyecto JSON. Los botones se activan cuando todas las frases tienen sus marcas.

### La forma de onda

- Se dibuja a partir del audio, sin subir nada a ningún sitio.
- **Clic o arrastre** sobre la onda para saltar a ese punto.
- **Zoom** de x1 a x40 con el deslizador o los botones **−** y **+**. Con zoom, la onda se desplaza para seguir al cabezal.
- Líneas **verdes**: inicio de cada frase. Líneas **ámbar**: marcas de palabras. Línea **blanca**: posición actual.
- Si el navegador no puede analizar la onda de un formato raro, la onda muestra un aviso y el clic para saltar sigue funcionando.

### Tiempos por frase y por palabra

- En modo **frase**, el inicio es el momento en que pulsaste Espacio y el fin es el inicio de la frase siguiente. La última frase termina al final del audio.
- En modo **palabra a palabra**, cada palabra tiene su propio inicio; el fin de una palabra es el inicio de la siguiente y el de la última es el fin de la frase.
- Al pasar de *Por frase* a *Palabra a palabra*, la primera palabra de cada frase ya marcada hereda la marca de la frase. Al volver a *Por frase*, se queda el inicio de la primera palabra.
- Al importar un proyecto sin tiempos por palabra (por ejemplo, un SRT), la app pasa a modo *Por frase*.

### Ajuste fino

- Haz clic en una **frase** o en una **palabra** de la lista para seleccionarla.
- **← / →**: mueve la marca seleccionada 10 ms. Con **Shift**, 100 ms. Con **Alt**, 1 ms.
- Botones **−100 −10 +10 +100** para lo mismo con el ratón.
- Mover una frase en modo palabra a palabra desplaza también todas sus palabras.
- **Desplazamiento global**: suma o resta milisegundos a todas las marcas a la vez. Se aplica en vivo al escribir y se guarda en el historial al confirmar. El final del audio no se mueve.

### Velocidad de reproducción

- Deslizador de **0,5x a 1,5x** (o teclas **[** y **]** en pasos de 0,05).
- La app activa `preservesPitch` para que el tono no cambie. El indicador **Tono conservado** aparece en verde cuando el navegador lo permite; si no, muestra **Tono no garantizado**.

### Vista previa 9:16

- Panel vertical con la frase que suena en ese momento en grande y la traducción debajo.
- Antes de la primera marca muestra la próxima frase atenuada.
- Se oculta o se muestra con el botón **Vista previa** o la tecla **V**.

### Proyectos en el navegador

- **Guardar** (o **Ctrl+S**) guarda el proyecto en el almacenamiento local del navegador (IndexedDB), con el audio incluido si cabe.
- La lista de proyectos permite **Cargar** y **Borrar**.
- Si un proyecto se guarda sin audio (porque el archivo no cupo), al cargarlo se pide cargar el audio aparte.
- Los datos se quedan en ese navegador y en ese equipo.

### Exportar e importar

| Formato | Contenido |
| --- | --- |
| **SRT** | Frase y, si existe, traducción en una segunda línea. Tiempos `HH:MM:SS,mmm`. |
| **ASS** | Estilo `Default` (Arial 64, blanco con borde, abajo al centro). Frase y traducción en dos líneas. |
| **ASS karaoke** | Estilo `Karaoke` con etiquetas `{\kf<cs>}` por palabra: la parte cantada se pinta en ámbar. Si una frase no tiene marcas por palabra, el tiempo se reparte entre sus palabras según su longitud. La traducción va debajo sin karaoke. |
| **VTT** | WebVTT con los mismos textos. Tiempos `HH:MM:SS.mmm`. |
| **Proyecto JSON** | Todo el proyecto: frases, traducción, marcas, palabras, modo, duración y desplazamiento. Incluye las frases sin marcar. |

- **Importar SRT**: lee un SRT existente para corregirlo. Acepta BOM, saltos CRLF, índice numérico opcional, milisegundos con coma o punto y etiquetas HTML sencillas (`<i>`, `<b>`…). Si un bloque tiene dos líneas, la segunda pasa a ser la traducción. Los huecos entre frases se ajustan: cada frase termina donde empieza la siguiente.
- **Importar JSON**: lee un proyecto exportado antes. El servidor valida el formato y aplica el desplazamiento global.
- El desplazamiento global se aplica a los tiempos al exportar; en el JSON exportado queda aplicado y el campo vuelve a 0.

Ejemplo de SRT exportado:

```srt
1
00:00:05,602 --> 00:00:07,525
Primera frase de la canción
الترجمة الأولى

2
00:00:07,525 --> 00:00:08,648
Segunda frase aquí
الترجمة الثانية
```

Ejemplo de ASS karaoke:

```ass
Dialogue: 0,0:00:05.60,0:00:07.52,Karaoke,,0,0,0,,{\kf44}Primera {\kf37}frase {\kf36}de {\kf39}la {\kf36}canción\Nالترجمة الأولى
```

## Atajos de teclado

Los atajos no se activan mientras escribes en un cuadro de texto o en un campo.

| Tecla | Acción |
| --- | --- |
| **Espacio** | Empezar a marcar, marcar la siguiente frase o palabra, o reanudar si está en pausa |
| **P** | Reproducir o pausar |
| **Retroceso** | Quitar la última marca |
| **← / →** | Ajustar la marca seleccionada −10 / +10 ms |
| **Shift + ← / →** | Ajustar −100 / +100 ms |
| **Alt + ← / →** | Ajustar −1 / +1 ms |
| **+ / −** | Acercar o alejar la onda |
| **[ / ]** | Bajar o subir la velocidad 0,05 |
| **M** | Cambiar entre modo frase y modo palabra |
| **V** | Mostrar u ocultar la vista previa |
| **Ctrl+Z** | Deshacer |
| **Ctrl+Shift+Z** o **Ctrl+Y** | Rehacer |
| **Ctrl+S** | Guardar el proyecto en el navegador |

## Deshacer y rehacer

El historial cubre las marcas, las palabras, el ajuste fino, el desplazamiento global, el reinicio y el cambio de modo. Cambiar la letra o cargar/importar un proyecto reinicia el historial.

## La API local

La página usa estas rutas del servidor local. Todas viven en `127.0.0.1` y aceptan el proyecto en JSON.

| Método y ruta | Devuelve |
| --- | --- |
| `GET /` | La página de la app |
| `POST /api/export/srt` | SRT |
| `POST /api/export/ass` | ASS |
| `POST /api/export/vtt` | VTT |
| `POST /api/export/ass-karaoke` | ASS karaoke |
| `POST /api/export/json` | Proyecto JSON normalizado |
| `POST /api/import/srt` | Proyecto JSON a partir de un SRT |
| `POST /api/import/json` | Proyecto JSON validado y normalizado |

Un JSON o SRT no válido devuelve el código 400 con un mensaje en español.

## Tests

```bash
cargo test
```

- `tests/export.rs`: la exportación de la v1 (tiempos SRT y ASS, frases, SRT y ASS completos, casos vacíos). No se ha tocado.
- `tests/v2.rs`: VTT, SRT y ASS con traducción, normalización (desplazamiento global, fines de palabra, límites), JSON, palabras estimadas, karaoke ASS (marcas reales y estimadas, suma de duraciones en centésimas) e importación de SRT con sus errores.
- `tests/router.rs`: la API HTTP de punta a punta (página, exportaciones, importaciones y errores 400).

La página repite en JavaScript parte de la lógica (marcas, palabras y construcción del proyecto) y la interfaz no tiene tests automáticos en Rust: se probó a mano en Chromium.

## Estructura

```
LetraSync/
├── Cargo.toml
├── LICENSE
├── README.md
├── docs/
│   └── capturas/          # Capturas de uso
├── src/
│   ├── main.rs            # Servidor axum en 127.0.0.1
│   └── lib.rs             # Tiempos, exportaciones, importación de SRT, JSON y API
├── static/
│   └── index.html         # Página única (HTML, CSS y JS). Va incrustada en el binario
└── tests/
    ├── export.rs          # Tests de la exportación de la v1
    ├── v2.rs              # Tests de las funciones nuevas
    └── router.rs          # Tests de la API HTTP
```

## Licencia

MIT. Consulta [LICENSE](LICENSE).
