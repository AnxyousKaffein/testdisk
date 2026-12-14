# photorec-rs

Carver de archivos estilo PhotoRec en Rust puro: escaneo SIMD paralelo de
453 firmas extraídas automáticamente de los `file_*.c` originales de
TestDisk/PhotoRec (C), más defragmentación por validación estructural.

## Qué hace mejor que el C original

El carver C pega clusters físicamente en orden y solo retrocede unos pocos
fragmentos (`get_prev_file_header`: ≤3 fragmentos / 200 MB, 5 intentos). En
fragmentado real eso produce archivos rotos o ausentes (ver
`/mnt/NVME/rustrec/RESULTADOS.md`: 0/6 exactos en fragmentado).

Este carver, en cambio:

- **JPEG**: decodifica el scan (Huffman/DHT/SOF del propio fichero) y solo
  acepta una continuación si la entropía sigue decodificando MCU a MCU.
  Un cierre solo es creíble si tras el último MCU viene el EOI.
- **PNG**: valida cada chunk (longitud + CRC32) antes de aceptar un pegado.
- **MP4/MOV**: valida la cadena de átomos y, dentro de `mdat`, la coherencia
  de la cadena de unidades NAL (H.264 length-prefixed). El caso
  moov-al-final se resuelve buscando el cluster que contiene el `moov`.
- **Defragmentación**: en cada ruptura de frontera de cluster se puntúan
  candidatos en toda la imagen (2 clusters de señal) y se continúa con el
  mejor, con backtracking acotado y presupuesto compartido.
- **Velocidad**: escaneo con `memchr` (SIMD) repartido entre workers y
  ranking de candidatos JPEG en paralelo (`thread::scope`).

## Uso

```sh
photorec-rs <imagen> <dir_salida> [--cluster 4096] [--workers N]
```

Los genéricos sin validador (firmas cortas de otros formatos) solo se
escriben si llegan a un extremo conocido: el foco del proyecto son
imágenes y vídeo normales (JPEG, PNG, MP4/MOV y afines HEIC/3GP), que son
los que el usuario necesita en buen estado.

## Tests

```sh
CARGO_TARGET_DIR=/mnt/NVME/rustrec/target cargo test --release
```

Incluyen decodificación JPEG contigua y defragmentación JPEG/MP4
(moov principio/final)/PNG contra el banco sintético en
`/mnt/NVME/rustrec/bench` (se saltan si el banco no está).
