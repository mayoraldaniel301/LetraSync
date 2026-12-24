![LetraSync](assets/banner.png)

# LetraSync

Servidor local para sincronizar la letra de un audio y exportar subtítulos en **SRT** y **ASS**.

- Sin cuentas.
- Sin internet: todo ocurre en tu equipo.
- El audio no se sube a ningún sitio; el navegador lo lee directamente del archivo.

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

1. **Carga el audio** con el selector de archivo. Se acepta cualquier formato que entienda tu navegador (MP3, WAV, OGG, M4A…).
2. **Escribe la letra**: una frase por línea. Las líneas vacías se ignoran.
3. **Marca cada frase**: pulsa **Empezar** (o la barra espaciadora) y, mientras suena el audio, pulsa **Espacio** al inicio de cada frase. La lista muestra la frase que toca marcar y el tiempo de cada frase ya marcada.
   - **Retroceso** deshace la última marca.
   - **Reiniciar** borra todas las marcas y vuelve al segundo 0.
   - Si el audio está en pausa, **Espacio** lo reanuda.
4. Deja que el audio llegue al final. Entonces se activan los botones **Descargar SRT** y **Descargar ASS**.

Los archivos se descargan con el mismo nombre del audio y extensión `.srt` o `.ass`.

## Cómo se calculan los tiempos

- El inicio de cada frase es el momento en que pulsaste **Espacio**.
- El fin de una frase es el inicio de la frase siguiente.
- El fin de la última frase es el final del audio.
- Si repites una marca o el audio termina antes de tiempo, el fin nunca queda antes del inicio.

### SRT

```srt
1
00:00:01,250 --> 00:00:03,500
Primera frase

2
00:00:03,500 --> 00:00:06,000
Segunda frase
```

### ASS

Incluye una cabecera `[Script Info]`, un estilo `Default` (Arial 64, blanco con borde negro, abajo al centro) y una línea `Dialogue` por frase. Los tiempos van en centésimas de segundo (`0:00:01.25`), como pide el formato ASS.

```ass
Dialogue: 0,0:00:01.25,0:00:03.50,Default,,0,0,0,,Primera frase
Dialogue: 0,0:00:03.50,0:00:06.00,Default,,0,0,0,,Segunda frase
```

## Tests

```bash
cargo test
```

Los tests de `tests/export.rs` cubren:

- El formato de tiempos SRT y ASS.
- La construcción de frases: fin según la marca siguiente, fin de la última frase y textos recortados.
- La salida SRT completa (bloques numerados, separadores y caso vacío).
- La salida ASS (cabecera, estilo, líneas `Dialogue`, saltos de línea escapados y caso vacío).

La página del navegador repite la misma lógica de exportación en JavaScript. Los tests de Rust no cubren esa parte.

## Estructura

```
LetraSync/
├── Cargo.toml
├── LICENSE
├── README.md
├── src/
│   ├── main.rs        # Servidor axum en 127.0.0.1
│   └── lib.rs         # Frases, tiempos y exportación SRT/ASS
├── static/
│   └── index.html     # Página única (HTML, CSS y JS). Va incrustada en el binario
└── tests/
    └── export.rs      # Tests de la exportación
```

## Licencia

MIT. Consulta [LICENSE](LICENSE).
