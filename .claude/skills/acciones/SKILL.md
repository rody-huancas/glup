---
name: acciones
description: Cómo se agrega o cambia una acción sobre archivos en Glup, de punta a punta - definición en actions.json, cuándo aparece según el tipo y la cantidad de archivos, pasos intermedios (formatos, niveles, ordenar, elegir páginas), servicio en Rust, nombres de salida, carpeta de destino, ZIP, progreso, cancelación, red de seguridad, resultado en el panel, historial y herramientas rápidas. Úsala ante «agrega una acción», «nueva herramienta», «convertir X a Y», «que Glup haga…», o al revisar un PR que toque modules/actions, modules/pdf, modules/sign o src-tauri/src/services. Va junto con convenciones, desktop-ui y tauri-rust.
---

# Acciones de Glup

Una **acción** es lo que Glup hace con los archivos que le sueltas: convertir, reducir peso, unir,
separar, firmar, juntar en ZIP… Todas siguen el mismo recorrido, para que la persona siempre vea lo
mismo: suelta, Glup come, elige, Glup trabaja, resultado.

## El recorrido

1. **Soltar o elegir archivos.** La cantidad se muestra al instante; mientras Rust lee la
   información (`get_files_info`, solo metadatos y los primeros bytes) se ve un skeleton y Glup
   mastica.
2. **Elegir la acción.** Las acciones posibles salen de `modules/actions/constants/actions.json`
   según el tipo de archivo (`pdf`, `image`, `pdf-mixed`, `any`) y la cantidad
   (`single`, `multiple`, `any`). Una es la principal (botón mint).
3. **Paso intermedio** (opcional): elegir formato, nivel, orden de archivos o páginas. Con "Volver".
   Mientras hay un paso con lista o cuadrícula, la isla queda fijada. Las acciones que necesitan una
   pantalla entera (Firmar, Organizar páginas) ocultan el menú lateral, retienen la isla
   (`panel.fullScreen`) y preguntan antes de salir si hay cambios.
4. **Guardar en**: misma carpeta, carpeta "Glup" junto al original o una carpeta elegida. Se elige
   **antes** de ejecutar y se recuerda en `settings.json`. Con varios archivos, el interruptor
   «Entregar todo en un ZIP».
5. **Trabajar**: tarea en segundo plano con su etapa en palabras llanas, barra y Cancelar:
   «Descargando lo que necesito… 120 de 514 MB» → «Comprobando la descarga…» → «Preparándome…» →
   la acción («Pasando a texto… 35 %», «N de M») → «Guardando…». La barra solo se llena mientras algo
   se cuenta; si no, se mueve sola, y nunca queda llena y quieta. Si la acción necesita descargar algo
   la primera vez, primero se eligen las opciones, después se pide permiso y «Descargar» lanza **una
   sola tarea** (descarga y acción), con una sola tarjeta y un solo Cancelar (`withLearning`). Las
   palabras de cada acción van en `WORKING_TEXTS` y las de las etapas en `STAGE_TEXTS`. La isla puede
   recogerse; la tarea sigue y avisa al terminar.
6. **Resultado**: al terminar avisa una sola vez (toast en el panel o notificación de Windows, ver
   `isla-y-mascota`). Glup feliz, «Listo · de 2,4 MB a 680 KB», con Abrir y Ver en carpeta. Errores
   parciales con Glup confundido y los nombres que fallaron. Se guarda en el historial.

## Agregar una acción, paso a paso

1. **Definirla** en `actions.json`: `id` en inglés, `label` en español, `fileType`, `fileCount`,
   `primary`. Si todavía no está implementada, se muestra con «Esto lo aprendo pronto» (lista de
   implementadas en `constants/implemented.ts`).
2. **Paso intermedio**, si lo necesita: un componente en el módulo que corresponde (`actions`,
   `pdf`, `sign`) y su estado en el flujo de `useActionSelection`. Las opciones viajan en `options`.
3. **Servicio en Rust** en `services/<área>/<acción>.rs`, puro en lo posible, con su `struct …Params`.
   Lo despacha `services/actions.rs` según el `action_id`.
4. **Nombre de salida** con un `OutputKind` de `services/naming.rs` (agregar uno nuevo si hace
   falta, con su prueba). Nombres en español y con guiones: `contrato-unido.pdf`,
   `foto-comprimida.jpg`, `contrato-paginas/`.
5. **Progreso y cancelación** (skill `tauri-rust`, reglas 3 y 4). Varios archivos independientes, en
   paralelo con el límite de `parallel.rs`.
6. **Red de seguridad** si la salida tiene pérdida, y «no guardar si no mejora» si la acción busca
   bajar el peso (skill `tauri-rust`, regla 10). El mensaje explica por qué en lenguaje simple.
7. **Resultado y textos**: el resumen en `utils/result.ts` y los textos en `constants/texts.ts`
   (`RESULT_TEXTS`). El detalle del historial («Peso reducido: de 3,8 MB a 1,6 MB», «Unido · 3
   archivos · 24 páginas»). Si la acción ahorra espacio o pasa audio a texto, la entrada lleva además
   `saved` (bytes) o `seconds`: de ahí salen los números de «Tu semana» en Inicio, nunca del texto.
8. **Habilidades**: toda acción se agrega al catálogo `modules/tools/constants/tools.json` (familia,
   ícono, nombre y descripción corta; `actionId` igual al de `actions.json`). `family` es la única
   fuente de la familia (Imágenes, PDF, Audio y video, Texto, Portapapeles, Tu PC): de ahí salen la
   página de la familia, los grupos del buscador y el color de su tarea. Pasa por el mismo flujo que
   el drop (nunca ejecuta a ciegas).
9. **Pruebas**: Rust con archivos generados (casos normales, nombres repetidos, cancelación, archivos
   raros), y Vitest para la lógica del paso intermedio.

## Reglas de las acciones

- **Orden.** Lo que se suelta junto va en orden natural de nombre (`naturalOrder`: audio 2 antes que
  audio 10) y entre tandas en el orden en que llegó. Los resultados y «Copiar todo» respetan siempre ese
  orden, aunque se procesen en paralelo.
- **Tanda nueva.** Con la anterior terminada, soltar archivos nuevos quita solo sus resultados de la vista
  (los archivos hechos se quedan donde están). Con la anterior trabajando, los que sirvan para la misma
  acción se suman al final (`GROWING_ACTIONS` en TypeScript y en Rust, `joinTask`). Las que hacen un solo
  resultado con todos (unir, ZIP, a PDF) no crecen: los archivos nuevos empiezan su propia selección.
- **El original nunca se toca.** Siempre un archivo nuevo, en el destino elegido.
- **Nada sale de la computadora.** Ninguna acción usa servicios en línea.
- **Formatos y casos raros**: un archivo protegido con contraseña, roto o en un formato que no se
  puede leer se informa con un texto claro («Este PDF tiene contraseña, todavía no puedo abrirlo») y
  las demás piezas del lote siguen.
- **Licencias**: una acción que necesita una librería nueva cumple la skill `convenciones`, regla 12.
  Si la única forma es una librería GPL/AGPL, la acción no se hace así: se discute en un issue.
- **Contraseñas**: viajan solo en las opciones de la tarea, nunca se guardan (ni en `settings.json`,
  ni en el historial, ni en logs) y Rust no las imprime. «Quitar contraseña» solo funciona con la
  contraseña correcta (se comprueba antes con `check_pdf_password`): nada de adivinar ni forzar. El
  cifrado es AES-256 (PDF 2.0, revisión 6) con lopdf y una clave aleatoria (`getrandom`).
- **Fotos de iPhone (HEIC/HEIF) y AVIF**: entran en todas las herramientas de imágenes. Las abre
  Windows con sus extensiones de Microsoft Store («Extensiones de imagen HEIF» + «Extensiones de vídeo
  HEVC», «Extensión de vídeo AV1»); si no puede, el mismo FFmpeg de los videos. Antes de una acción, si
  Windows no puede y FFmpeg no está, se pide descargarlo (`photos` en `LEARNABLES`, el mismo FFmpeg)
  y corre en la misma tarea. Siempre derechas, la principal de una ráfaga, el mosaico entero y en
  sRGB. Las miniaturas las hace Rust (`get_image_preview`): el webview no muestra HEIC.
- **Qué ocupa espacio** (`services/space`, `modules/space`, página `space` de Tu PC): solo lee. Cada
  carpeta se lista en pocas llamadas (`FileIdBothDirectoryInfo`: tamaño en disco, id y etiqueta de
  reparse de muchas entradas a la vez, sin abrir archivos), con una cola compartida para la mitad de los
  núcleos; el árbol crece bajo un candado por carpeta y la pantalla lo pide mientras analiza. Los
  archivos solo en la nube se cuentan aparte, las uniones y enlaces simbólicos no se siguen (las carpetas
  de OneDrive sí, tienen otra etiqueta) y un archivo con varios nombres (enlaces duros, pnpm) se cuenta
  una vez por su id. El mapa es un treemap propio en SVG (`utils/treemap.ts`). «Mandar a la papelera»
  nunca en Windows, programas ni AppData, ni en un proyecto, un programa o un archivo conocido que no se
  borra, ni en una carpeta que tenga cualquiera de esos adentro a cualquier profundidad: el análisis
  marca cada carpeta mientras la lee (`folder_marks`, las reglas de Archivos repetidos) y la marca sube a
  las de arriba, así `trash_block` responde sin volver a recorrer y dice por qué en una línea. Los
  archivos y carpetas grandes conocidos (discos virtuales, pagefile, juegos, copias del iPhone, cachés)
  viven en `services/space/known.json` con su explicación y si se pueden borrar. El color del mapa es el
  tipo que más pesa adentro, más pálido cuanto menos domina (`utils/colors.ts`, letras siempre legibles).
- **Renombrar en lote** (`services/rename`, `modules/rename`, página `batch-rename`): reglas puras en
  orden (`rules.rs`), nunca sobre la extensión; los conflictos (`check.rs`) bloquean «Aplicar». Se
  aplica en dos pasos (nombre temporal único y definitivo) con el registro escrito antes (`journal.rs`:
  `.json` + `.log`), así a↔b funciona y «Deshacer» (aviso e Historial) sirve aunque Glup se cierre a la
  mitad (`spawn_recovery`). Su opción del clic derecho es una línea propia en `*\shell` (`ANY_FILE`),
  no dentro de «Glup».
- **Carpetas automáticas** (`services/auto_folders`, `modules/auto-folders`, página `auto-folders` de Tu
  PC): reglas «Cuando llegue [tipo] a [carpeta], [acción] y [el original]», solo con los archivos sueltos
  de la carpeta y solo mientras Glup está abierto. Las acciones posibles son las de `tools.json` con
  `"auto": true` (las mismas que `AUTO_TOOLS` en `rules.rs`; una prueba lo comprueba) y guardan sus
  opciones como las manda el paso del panel. Windows avisa los cambios (`watcher.rs`,
  `ReadDirectoryChangesW`, sin revisar cada tanto); solo cuenta un nombre nuevo (`Known`), nunca una
  descarga en curso, y se espera a que el tamaño quede quieto 3 s y nadie lo tenga abierto
  (`settle.rs`). La cola tiene límite y va de a 4 por regla (`queue.rs`) en un hilo de prioridad baja
  que espera mientras corre una tarea de la persona; las acciones usan `actions::run_with` con su propio
  Cancelar y 2 hilos. Lo que Glup produce se recuerda y nunca se vuelve a tomar; lo que termina de llegar
  durante una tanda espera a que sus resultados queden anotados. Al abrir, lo que llegó con Glup cerrado
  (por su fecha de creación) se hace si son hasta 10; si son más, se pregunta. Si falta una descarga
  (`runner::missing`), la regla se pausa con sus archivos y la pantalla pide permiso con
  `LearnModelStep`. El original va a la papelera solo si el resultado está en el disco y no vacío
  (`trash_done`), con «Deshacer» en el Historial (`auto-trash`); Ordenar usa el registro de Ordenar una
  carpeta. Un solo aviso para todo lo hecho (`summary_line`), en la isla o con notificación si Glup está
  oculto; cada línea del Historial dice qué regla la hizo (`rule`).
- **Crear y leer un QR** (`services/qr`, `modules/qr`; páginas `qr-create` y `qr-read` de Texto):
  `content.rs` arma lo que guarda (texto, WiFi con sus caracteres escapados, WhatsApp con código de país,
  vCard, mailto), `render.rs` lo dibuja (formas, colores, logo con corrección H) como PNG o SVG, y cada
  vista previa se lee de vuelta con el lector (`rxing`) antes de guardar; contraste bajo o puntos más
  claros que el fondo se avisan. Sin original, se guarda en Descargas (o su carpeta Glup, o la elegida);
  el historial nunca guarda la contraseña de un WiFi. Leer: imágenes en Rust, cada página de un PDF
  dibujada con pdf.js, la zona de la pantalla (`screen_text::start_for(CaptureMode::Codes)`; en el modo
  de texto también se ofrecen los códigos de la zona) y la imagen copiada. `parse.rs` dice qué es y avisa
  de enlaces sospechosos; nada se abre solo. «Leer QR» del clic derecho es una página con `actionId`.
- **Descargas** (`background/download.rs`, para todos los modelos y FFmpeg): cada modelo se pide
  primero a la copia de Glup (release `models-v1` del repo, `ModelFile.url`) y, si no está, a su origen
  en una revisión fija (`fallback`); `fetch_first` decide el orden y el SHA-256 comprueba los mismos
  bytes. Las copias se publican con `scripts/publish-models.ps1` (ver CONTRIBUTING.md). FFmpeg no tiene
  copia propia (sería distribuirlo, con todo su código fuente). Se conecta primero solo
  por IPv4 (`FAMILIES`) y después por todas las direcciones, porque donde IPv6 está configurado pero no
  sale, cada dirección IPv6 espera hasta agotar el tiempo; un corte a mitad se reanuda solo
  (`ATTEMPTS`) y un servidor que responde 200 al reanudar empieza de cero. En desarrollo deja en la
  consola `[glup:descarga]` las redirecciones, el estado, el rango y dónde se cortó.
- **Fecha y ubicación**: Convertir, Reducir peso y A JPG guardan en la salida la fecha de la foto, la
  cámara y, solo si «Quitar ubicación» está apagado (encendido por defecto, en `settings.json` como
  `keepLocation`), el GPS. Solo JPG, PNG y WebP; AVIF, ICO y PDF no llevan EXIF.
- **Videos**: FFmpeg (LGPL, aparte; skill `convenciones`, regla 12) con `h264_mf` y `aac`, nunca
  `libx264`. Todo lo que decide (tamaño de imagen, tasas de bits, argumentos) es puro en
  `services/video/plan.rs`; el proceso se lanza en `encode.rs`, con progreso leído de `-progress` y
  Cancelar que lo detiene y borra el archivo a medias. Uno a la vez.
- **Tamaño para redes** (`services/social`, `modules/social`): las medidas viven en
  `modules/social/constants/sizes.json` (las pruebas de Rust lo leen también). El encuadre se calcula en
  la pantalla (`utils/frame.ts`: centro y zoom, nunca fuera de la foto, empieza en la cara que encuentra
  el detector de Windows) y viaja a Rust como un `Frame` de 0 a 1 por foto; «Que entre completa»
  rellena con un color o con la misma foto desenfocada. Salida `<nombre> (Instagram historia).jpg`.
- **Marca de agua en fotos** (`services/photo_mark`, `modules/photo-mark`; la de PDF es otra): texto con
  las fuentes de Windows dibujadas con `ab_glyph`, o un logo PNG; 9 lugares con margen o «En mosaico»
  (repetida y girada 30°). Tamaño y margen por el lado corto de cada foto, con las mismas reglas en
  `layout.rs` y `utils/layout.ts` (la vista previa en vivo es lo que se guarda). La última configuración
  (y el logo) queda en `marca.json`. Salida `<nombre> (marca).jpg`.
- **Mejorar calidad** (`services/upscale`, `modules/upscale`): Real-ESRGAN (BSD-3) en dos niveles,
  «Rápido» (`realesr-general-x4v3`, 4,9 MB) y «Más detalle» (`realesrgan-x4plus`, 67 MB), descargados con
  permiso y en Lo que aprendí. Corre con la misma sesión de ONNX Runtime que Quitar fondo
  (`BackgroundSession::run_shaped`, DirectML con caída a procesador), por bloques de un solo tamaño con
  solapamiento (`tiles.rs`: el tamaño fijo evita que DirectML prepare el modelo otra vez por cada
  bloque); «Mismo tamaño» (x1, por defecto) es el x4 vuelto a su tamaño con Lanczos, más nítido y con menos ruido, y sale como `<nombre> (mejorada).jpg`; x2 es el x4 promediado de a 2 × 2. Límite de 40 MP de salida. Red de seguridad
  (`looks_broken`): si el resultado reducido no se parece a la foto, no se guarda. «Antes / Después» con
  cortina sobre un pedazo de la foto antes de procesar todo.
- **Subtítulos** (`services/subtitles`, `modules/subtitles`): escucha con `transcribe::listen_files`
  (el mismo Whisper, tarjeta o procesador, y la misma descarga con permiso), y `cues::build` arma frases
  de 2 líneas de 42 caracteres y hasta 6 s, que la pantalla deja corregir (`utils/cues.ts`). Al guardar:
  .srt aparte (`<nombre>.srt`), pista sin recodificar (`burn::embed_args`: mov_text en MP4/MOV, srt en
  MKV, webvtt en WebM; otros formatos no la ofrecen) o pegados en la imagen con libass (en el FFmpeg
  LGPL): un `.ass` con el estilo de Glup y un `fonts.conf` con las fuentes de Windows en una carpeta
  temporal donde corre FFmpeg (así el filtro no lleva rutas que escapar), y la imagen con `h264_mf`.
  Etapas: preparando, escuchando, armando frases (`Stage::Phrasing`) y guardando.
- **Video a GIF** (`services/media/animation.rs`): GIF con paleta propia del tramo (`palettegen`
  `stats_mode=diff` + `paletteuse` `sierra2_4a`) o WebP animado (`libwebp_anim`). El peso se estima al
  instante (`utils/animation.ts`) y cada vista previa real corrige la estimación de ese video; «Guardar»
  copia la vista previa si nada cambió. Recortar, Subtítulos y Video a GIF guardan con
  `actions::run_single` (un archivo, un resultado, como tarea).
- **Sacar el audio y Recortar** (`services/media`, `modules/media`): el mismo FFmpeg, con argumentos
  puros (`extract.rs`, `trim.rs`, `preview.rs`) y probados contra tonos y videos que FFmpeg genera en
  una carpeta temporal. Sacar el audio: MP3 con `libmp3lame` (LGPL, viene en el build), M4A con `aac`
  o WAV; si el sonido ya está en ese formato se copia (`-c:a copy`) y el Historial lo dice. Recortar
  es una pantalla completa (como Organizar): «Rápido» copia y empieza en el cuadro clave anterior
  (`keyframe_before`, se muestra antes de guardar), «Exacto» recodifica (`h264_mf`, o VP9/Opus en
  WebM); salida `<nombre> (recorte).ext` (`OutputKind::Trimmed`). El reproductor lee el archivo por
  el protocolo `glupmedia` (`serve.rs`: solo los archivos que abrió la pantalla, por un token, con
  Range); si el WebView no lo reproduce (por extensión o por códec: HEVC de celular, AC-3), una copia liviana en `%TEMP%\glup-recorte` que
  `close_media` borra al salir.
- **Sacar texto**: el OCR de Windows (`Windows.Media.Ocr`, crate `windows`) desde Rust; nada que
  descargar. En un PDF, las páginas con texto seleccionable las lee pdf.js tal cual y solo las
  escaneadas se renderizan y pasan por el OCR. Rust arma el texto (`services/text/compose.rs`, por
  archivo y «Página N») y lo guarda como `.txt`. Fuera de Windows la acción no aparece
  (`PLATFORM_ACTIONS`).
- **Texto sobre las páginas** (marca de agua, números): `services/pdf/stamp.rs` lo dibuja encima del
  contenido, derecho como se ve la página (respeta `/Rotate` y el recuadro), con Helvetica estándar
  (sin incrustar fuentes). La vista previa del paso usa los mismos números que Rust.
- **Escanear documento** (`services/scan/`, `modules/scan`): fotos de hojas a un PDF recto y limpio.
  Pantalla entera como Organizar. Rust abre cada foto una vez (derecha, HEIC y AVIF incluidos) y guarda
  una copia de 1600 px para la revisión; ahí busca la hoja con código propio, sin OpenCV:
  - Umbral de Otsu, la región clara más grande, la envolvente convexa de sus filas y el cuadrilátero de
    mayor área.
  - Solo cuenta como hoja si es convexa, cubre el 12 % de la foto, la llena y tiene bordes nítidos;
    si no, propone la foto entera y lo dice.
  Las esquinas viajan como proporciones (0 a 1) de la foto. El PDF final vuelve a leer las fotos
  enteras:
  - Homografía propia y una página a su proporción real (A4 o Carta si se parece, con 6 % de margen).
  - Se divide la luz del papel medida por bloques (quita sombras y el amarillo), y luego Color (más
    contraste), Gris o Blanco y negro (umbral adaptativo de Bradley, 1 bit por píxel con Flate).
  - Color y gris van en JPEG 80.
  - «Que se pueda buscar el texto» usa `ocr::recognize_words` y deja cada palabra invisible
    (`3 Tr`) en su caja, con Helvetica WinAnsi de ancho fijo y `Tz`.
  - Etapas `straightening`, `reading` y `saving`, con Cancelar entre hojas.
  - Un HEIC o AVIF que este Windows no abre (`pathNeedsPhotoTool`) hace que la pantalla pida
    descargar FFmpeg con el mismo paso que Convertir (`LearnModelStep` con `photos`). Lo pregunta solo
    la primera vez y después queda un aviso; al terminar la descarga, esas fotos se vuelven a abrir.
- **Desde el Explorador** (`services/explorer`, `modules/explorer`):
  - **Entradas:** el clic derecho «Glup» (subcomandos por tipo, con las herramientas de `tools.json`
    que tienen `menu`) y «Enviar a › Glup».
  - **Llegada de los archivos:** como argumentos; lo que llega en 500 ms con la misma opción es un
    solo pedido y una sola tarea.
  - **En el panel:** el pedido entra como un drop con la acción ya elegida (`openWith`). Si queda un
    paso (`menuNeedsStep` en `tools.json`, obligatorio junto a `menu`), o si es «Enviar a», la isla se
    abre en ese paso; si no, corre con las opciones de siempre y solo avisa al terminar.
  - **Ajustes y registro:** dos interruptores en Ajustes › General (`explorerMenuOff`, `sendToOff`).
    Las entradas se reescriben al arrancar; el instalador (solo NSIS, sin MSI) las pone y las quita
    con `--install-shell` y `--uninstall-shell`.
  - **Una herramienta nueva en el menú:** basta con `menu` y `menuNeedsStep` en `tools.json`.
- **Lenguaje**: los nombres de acciones son verbos cortos («Reducir peso», «Unir», «A imágenes»).
  «Comprimir» no se usa para bajar el peso, porque se confunde con ZIP.

## Acciones existentes (referencia)

| Tipo | Acciones |
| --- | --- |
| Imagen (también HEIC/HEIF y AVIF) | Convertir (WebP, JPG, PNG, AVIF, ICO), Reducir peso (un HEIC sale en JPG), A PDF, Escanear documento (fotos de hojas → un PDF recto y limpio, en la familia PDF), Quitar fondo (transparente PNG o blanco JPG; la primera vez pide descargar el modelo) |
| Solo HEIC/HEIF (1+) | A JPG («Fotos de iPhone a JPG» en Habilidades y en Inicio: calidad Normal, Alta o Liviana; red de seguridad que compara con la foto) |
| PDF (1) | Reducir peso (Normal, Al máximo, peso objetivo), Firmar, Separar páginas, Organizar páginas (girar, quitar y reordenar), A imágenes, Poner contraseña, Marca de agua, Numerar páginas, Sacar imágenes |
| PDF con contraseña (1) | Quitar contraseña (la única; con otros archivos se rechaza: «Primero quítale la contraseña») |
| PDF (2+) | Unir, Reducir peso, Poner contraseña, Marca de agua, Numerar páginas, Juntar en ZIP |
| PDF + imágenes | Unir en un PDF, Juntar en ZIP |
| Video (1+) | Reducir peso (Para WhatsApp, Para correo, Lo más liviano o un peso máximo; la primera vez pide descargar FFmpeg) |
| Video (1+) | Sacar el audio (MP3 por defecto, M4A o WAV; Normal o Alta; ZIP con 2+) |
| Video (1) | Subtítulos (pantalla propia: idioma —español por defecto— y nivel de «Pasar audio a texto», escucha como tarea, frases para corregir, unir, partir y ajustar sobre el reproductor; se guardan como .srt aparte, como pista dentro del video o pegados en la imagen con «Fondo») |
| Video (1) | Video a GIF (la pantalla de Recortar con `purpose: 'gif'`: tramo sugerido de 15 s, ancho, cuadros por segundo, «Repetir siempre», GIF o WebP animado, peso estimado y vista previa real) |
| Audio o video (1) | Recortar (pantalla propia con línea de tiempo; si falta FFmpeg lo pide ahí; `fileType: "media"` abre «Elegir archivos» en «Videos y audios» y `menuTypes` lo pone en el clic derecho de ambos) |
| Imágenes (1+) | Tamaño para redes, Marca de agua y Mejorar calidad: cada una abre su pantalla completa de Imágenes (`modules/photo-tools`: foto a la izquierda con «Foto N de M», opciones a la derecha, «Guardar en», ZIP con 2+ y botón lila) y guarda con `run_action` como cualquier acción |
| Imagen (1) | Foto tamaño carnet (pasaporte 3,5 × 4,5, cuadrada 5 × 5 o a medida; foto y hoja 10 × 15 a 300 ppp; usa el modelo de Quitar fondo y el detector de rostros de Windows) |
| Audio (1+) y video (secundaria) | Pasar audio a texto (Whisper con la tarjeta de video si hay una que sirva —`glup-voz.exe`, Vulkan— y si no con el procesador; Ajustes › «Usar la tarjeta de video»: Automático o Nunca; el progreso dice con cuál; Rápido o Más preciso, cada nivel con su descarga; texto, .txt y .srt) |
| Imágenes, PDFs o ambos | Sacar texto (solo Windows: el OCR que trae el sistema; el resultado se lee en el panel, se copia o se guarda como .txt) |
| Cualquier mezcla (2+) | Juntar en ZIP |
| Sin archivos (Habilidades y su atajo) | Portapapeles (solo Windows, apagado hasta que se activa: recuerda textos e imágenes copiados, cifrados en la PC, para buscarlos y copiarlos de nuevo; no es una acción sobre archivos) |
| Sin archivos (Habilidades › Tu PC) | Rendimiento (solo lectura y cosas reversibles: uso de procesador, memoria y disco con frases, espacio de cada disco con enlace a Limpieza, batería y su salud, tiempo encendida y, aparte, último reinicio completo; las 5 apps que más usan, agrupadas por app, con «Cerrar» que pide confirmación y solo después ofrece forzar, nunca Windows ni Glup; «Al encender la PC» con interruptores sobre StartupApproved, como el Administrador de tareas. Lee cada 2 s solo con el panel abierto. Nada de «liberar RAM», limpiar el registro ni «acelerar») |
| Sin archivos (Habilidades › Tu PC) | Archivos repetidos (`services/duplicates`, `modules/duplicates`): busca en Descargas, Documentos, Imágenes, Escritorio y Videos (se quitan y se agregan carpetas; nunca Windows, programas, AppData ni la papelera). Tampoco entra en carpetas ocultas o con punto, ni en las de dependencias y compilación, ni en ninguna que sea un proyecto o un programa: la lista vive en `services/duplicates/skip.json` y el resumen dice cuántas saltó. Copias exactas por tamaño → inicio y final (64 KB) → blake3 completo, el mismo núcleo que usa Limpieza (`same.rs`); sin enlaces duros ni archivos solo en la nube (los cuenta). Desde 10 KB por defecto. «Fotos parecidas» opcional con un dHash propio, aparte y sin marcar. Preselección prudente (`preselect`): solo se marcan las copias claras, las que están en Descargas o tienen nombre de copia («(1)», «copia», «copy»). Si las copias están en carpetas tuyas distintas con nombres normales, el grupo queda en «Revisar» sin nada marcado. Nunca se quitan todas las copias de un grupo, y «Quitar X» pide confirmación con más de 50 archivos o más de 1 GB. Quitar va a la papelera en lotes, con `clean_files` de Limpieza |
| Sin archivos (Habilidades › Tu PC) | Ordenar una carpeta (Descargas por defecto u otra elegida: sus archivos sueltos a subcarpetas por tipo — `services/folder_sort/categories.json` — o por año y mes; vista previa obligatoria, «Ordenar» como tarea con progreso y Cancelar, y «Deshacer» en el resultado, el aviso y el Historial. Ver abajo) |
| Sin archivos (Habilidades, atajo o bandeja) | Copiar texto de la pantalla (solo Windows: se elige una zona sobre una imagen congelada y su texto va al portapapeles; no es una acción sobre archivos. El texto queda en el historial local para verlo y «Copiar de nuevo», salvo que se apague en Ajustes) |

## Ordenar una carpeta

No es una acción sobre archivos soltados: es una pantalla de Habilidades › Tu PC (`modules/folder-sort`,
`services/folder_sort/`), con el mismo recorrido de tarea (progreso, Cancelar, aviso, historial).

- **Qué se mueve**: solo los archivos sueltos de la carpeta; no entra en subcarpetas ni mueve
  carpetas ni accesos directos simbólicos. **No toca** descargas en curso (extensiones de
  `downloading` en `categories.json`: `.crdownload`, `.part`, `.tmp`, `.opdownload`…), archivos en
  uso (se prueba abrirlos sin compartir), ocultos o del sistema, ni los modificados hace menos de
  2 minutos. Lo que salta lo cuenta con su motivo.
- **Por tipo**: las carpetas y sus extensiones viven en `categories.json` (no en el código):
  Imágenes, PDFs, Documentos, Hojas de cálculo, Presentaciones, Videos, Audio, Comprimidos,
  Instaladores y «Otros» para lo demás. **Por fecha**: «2026» › «11 - Noviembre», según la fecha de
  modificación (mes con dos cifras para que se ordenen bien).
- **Vista previa obligatoria** (`preview_folder_sort`): un resumen por carpeta destino, desplegable,
  y lo que se salta. Rust guarda ese plan; `sort_folder` mueve **solo** ese plan, una vez, y antes
  de cada archivo comprueba que sigue igual (tamaño, fecha, no en uso).
- **Mover**: renombrar sin reemplazar (`MoveFileExW` sin `REPLACE_EXISTING`); a otro disco, copia
  nueva, comparación byte a byte y recién entonces se borra el original. Nombres con
  `OutputKind::Same` de `naming.rs` («contrato (2).pdf»).
- **Registro y Deshacer**: antes de mover el primer archivo se escribe `orden/<id>.json` (sin
  terminar) en la carpeta de datos, y cada paso se agrega al momento como una línea de
  `orden/<id>.log`: la carpeta creada, el movimiento **antes** de hacerlo (pendiente, con su destino
  exacto) y después (hecho o fallido). Al recuperar, un pendiente sin cerrar cuenta como movido solo
  si el archivo ya no está en el origen y está en el destino con su tamaño; si sigue en el origen, no
  se toca. Al terminar, todo queda en un solo `<id>.json` terminado.
  «Deshacer» devuelve cada archivo a su lugar y nombre, del último al primero; si ya no está (o es
  otro) o su lugar está ocupado, lo salta y lo dice. Borra solo las subcarpetas que creó Glup y solo
  si quedaron vacías. Cancelado a medias, lo que falta queda para otro «Deshacer».
- **Historial**: la entrada (id `orden-<id>`) se crea al empezar como «Ordené Descargas» · «120
  archivos · en curso» y se actualiza al terminar («120 archivos en 7 carpetas», con el registro en
  `undo` hasta que se deshace: «… · deshecho»). Si no movió nada, se quitan la entrada y el registro.
- **Glup cerrado a la mitad**: al iniciar, `spawn_recovery` busca en `orden/` los registros sin
  terminar; cada uno se da por terminado y su entrada queda (o se crea) como «se interrumpió (40 de
  120)», con «Deshacer». Uno que no llegó a mover nada se borra sin entrada.

## Checklist

- [ ] Definida en `actions.json` y visible solo cuando aplica.
- [ ] Respeta «Guardar en» y el ZIP cuando hay varias salidas.
- [ ] Progreso, cancelación y resultado como las demás.
- [ ] Original intacto; nombres con `naming.rs`.
- [ ] Red de seguridad si hay pérdida.
- [ ] Historial con un detalle claro.
- [ ] Pruebas en Rust y, si hay paso intermedio, en Vitest.
