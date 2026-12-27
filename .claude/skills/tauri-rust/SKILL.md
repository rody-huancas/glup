---
name: tauri-rust
description: Reglas obligatorias del lado nativo de Glup (apps/desktop/src-tauri, Rust + Tauri 2) - comandos, servicios, estado compartido, tareas en segundo plano con progreso y cancelación, procesamiento en paralelo, errores en español, seguridad de archivos, ventana de la isla, crates permitidos y pruebas. Úsala al crear, modificar o revisar cualquier cosa en src-tauri - «nuevo comando», «procesa esto en Rust», «agrega un crate», «por qué se congela la isla», «escribe una prueba en Rust». Va siempre junto con la skill convenciones; para una acción sobre archivos, suma la skill acciones.
---

# Lado nativo de Glup (apps/desktop/src-tauri)

**Antes, la skill `convenciones`.** Aquí solo va lo propio de Rust y Tauri.

## Estructura

```text
src-tauri/
├── Cargo.toml          Dependencias; perfiles dev optimizados para los crates de imagen
├── tauri.conf.json     Ventana de la isla, bandeja, permisos, actualizador (sin versión: la lee de Cargo.toml)
├── tauri.release.conf.json  Solo para el workflow Release: genera los archivos firmados del actualizador
├── capabilities/       Permisos de Tauri por ventana
└── src/
    ├── main.rs         Solo llama a lib::run
    ├── lib.rs          Builder: plugins, estado compartido (.manage) y registro de comandos
    ├── commands/       Un archivo por área: los #[tauri::command], delgados
    └── services/       La lógica, por área
        ├── <área>.rs                    Un concepto por archivo (naming.rs, destination.rs…)
        └── <área>/mod.rs + tests.rs     Áreas grandes en carpeta (image/, pdf/)
```

## Reglas obligatorias

1. **Comandos delgados.** Un `#[tauri::command]` en `commands/<área>.rs` recibe la petición, delega
   en `services/` y convierte el resultado. No contiene lógica de negocio. Todo comando nuevo se
   registra en `lib.rs` y su nombre se agrega a `src/shared/constants/events.ts` del frontend.
2. **Nunca bloquear la interfaz.** El trabajo pesado (imágenes, PDFs, ZIP, recorrer carpetas) corre
   en `tauri::async_runtime::spawn_blocking` o en un hilo aparte. Los comandos que hacen E/S son
   `async`.
3. **Tareas.** Una acción larga se registra al empezar (`tasks::start`) y guarda su resultado al
   terminar (`tasks::finish`), aunque nadie esté escuchando: así sobrevive a que la isla se recoja.
   El progreso tiene **un solo formato** (`services/progress.rs`): `ActionProgress` con su `stage`
   (`Downloading`, `Verifying`, `Preparing`, `Working`, `Saving`) y, si se puede contar, `current`
   / `total` / `detail`. Se emite siempre con `progress::emit`. Toda espera sin conteo se anuncia con
   su etapa (`ActionProgress::at(task, Stage::…)`): cargar un modelo es `Preparing`; escribir, la red
   de seguridad, el ZIP y el historial, `Saving`; el hash y desempaquetar, `Verifying`. Varias
   descargas de una tarea se cuentan como una sola con `DownloadSpan`.
   Una tarea que admite archivos mientras corre los recibe por `services/task_files.rs` (`TaskFiles`):
   `add` los deja en espera, `take` los recoge entre archivo y archivo, y un `take` vacío cierra la tanda
   (el siguiente `add` devuelve false y la interfaz empieza otra).
4. **Cancelación** con una bandera compartida (`ActionControl`) que se revisa entre archivos o
   páginas. Cada llamada de una tarea empieza con `control.begin(&task_id)` (nunca
   `cancelled.store(false)`): así una tarea hecha de varias llamadas (descargar y luego la acción)
   sigue cancelada de una a otra. Al cancelar: lo que ya terminó se conserva y se informa; un archivo
   único a medio escribir (un ZIP o un PDF unido) se borra.
5. **Paralelismo** con `rayon`, limitado por `services/parallel.rs` (la mitad de los núcleos, mínimo
   1 y máximo 8) para que la PC no se ponga lenta. Lo que depende del orden (páginas de un PDF) va en
   secuencia.
6. **Errores.** Las funciones devuelven `Result`. Nada de `unwrap()`, `expect()` ni `panic!` fuera
   de las pruebas. Los errores que pueden llegar a la pantalla van en español llano y salen de
   constantes, no de `error.to_string()` de una librería (ese detalle va al log).
7. **Parámetros agrupados** en un `struct <Algo>Params` cuando son más de 2 (skill `convenciones`,
   regla 5). Las peticiones de los comandos son structs con `#[derive(Deserialize)]` y
   `#[serde(rename_all = "camelCase")]`; las respuestas, con `Serialize` y el mismo renombrado.
8. **Funciones puras y efectos inyectados.** Lo que decide (nombres de salida, rangos, cálculos de
   tamaño, regiones de la ventana) es puro; el acceso al disco o al sistema se pasa como parámetro
   (por ejemplo `exists: impl Fn(&Path) -> bool` en `naming::output_path`) para poder probarlo.
9. **Seguridad de archivos** (skill `convenciones`, regla 10): nunca se abre un original para
   escritura. Los resultados van a la carpeta de destino elegida (`services/destination.rs`) con el
   nombre de `services/naming.rs`, que nunca sobrescribe (agrega « (2)», « (3)»). Los intermedios van
   a una carpeta temporal que se borra al terminar.
   **Comparar rutas** (una carpeta protegida, Descargas, la carpeta de una regla) siempre con
   `services/paths.rs` (`same_path`, `is_inside`, `normalized`): forma larga (`GetLongPathNameW`, un nombre
   8.3 como `RUNNER~1` es la misma carpeta), sin `\\?\`, con `\`, sin barra final y sin distinguir
   mayúsculas. Nunca `==` ni `starts_with` sobre el texto.
10. **Recompresión con red de seguridad.** Toda salida con pérdida (JPEG, imágenes dentro de un PDF)
    se compara con la original antes de reemplazarla; si difiere más del umbral o no se puede
    decodificar con seguridad, se conserva la original. Un resultado que no pesa menos no se guarda.
11. **Estado compartido** con `.manage()` en `lib.rs` y `State<T>` en los comandos; tipos con
    `Mutex`/atómicos. Lo que se guarda entre usos (`settings.json`, `history.json`, firmas) vive en la
    carpeta de datos de la app (`app_data_dir`), nunca junto al ejecutable.
12. **Ventana de la isla.** El marco y la región visible se manejan en `services/island_window.rs`:
    el webview decide dónde va la isla (`modules/dock`) y Rust da las pantallas con su área de trabajo
    (`get_island_screens`), pone la ventana (`set_island_frame`, recordando el marco) y la región como un
    rectángulo de la ventana (`set_island_area`); oculta en reposo, ese rectángulo no es clicable: la
    región queda vacía y solo el `cursor_tracker` lo vigila (`zone_hit`). El `cursor_tracker` mira la
    `zone` del pedido (lo que se ve o a lo que va), no la región, que es mayor mientras se mueve; la burbuja en reposo la pide
    redonda (`AreaShape { round }`, región elíptica). `set_island_frame` no recoloca la ventana si el
    marco no cambió (la burbuja se mueve dentro de su pantalla sin moverla). El arrastre lo sigue
    `island_drag.rs` (cursor y botón del mouse, hasta soltar). Los vigilantes (`island_watchdog.rs`)
    corrigen marco y región (vacía, si así debe estar). `taskbar.rs` dice si la barra de tareas se
    oculta sola y en qué borde. Las APIs de
    Windows van detrás de `#[cfg(windows)]`, con una versión vacía para los demás sistemas.
13. **Descargas** (`background/download.rs`): el SHA-256 se calcula mientras llegan los bytes; al
    reanudar se lee una vez la parte que ya estaba en disco. No se vuelve a leer el archivo entero
    al final. Lo que se desempaqueta se comprueba al escribirlo (`HashWriter`).
14. **Crates.** Solo licencias permisivas (skill `convenciones`, regla 12). Preferir crates en Rust
    puro; un crate que necesita una librería de C instalada aparte en Windows se discute antes.
    Excepción acordada: `ort` (ONNX Runtime, para «Quitar fondo»), que baja ONNX Runtime ya compilado
    al compilar y lo enlaza estático; no hay que instalar nada aparte ni empaquetar DLLs (DirectML lo
    trae Windows). La sesión del modelo vive en `services/background/session.rs`: se carga una vez,
    prueba la tarjeta gráfica con caída al procesador y se libera tras 5 minutos sin uso. Los
    crates pesados de imagen llevan `opt-level = 3` en `[profile.dev.package.*]`.
    Actualizaciones con `tauri-plugin-updater`, todo desde Rust (`services/updates.rs`): revisa al
    arrancar y cada 6 horas (en debug solo con `GLUP_UPDATE_CHECK=1`), guarda lo encontrado en
    `UpdateState` y lo instala con «Actualizar ahora». La versión vive solo en `Cargo.toml`
    (`pnpm version:set`). `getrandom` da la clave aleatoria de «Poner contraseña»; el cifrado AES-256
    lo hace lopdf.
    Videos: `ffmpeg.exe` se descarga una vez a `tools/` (solo sus bytes dentro del ZIP del build, con
    un `Range`; `flate2` lo descomprime) y se ejecuta como proceso aparte, sin ventana
    (`encode::hide_window`). Nunca se enlaza: ver la regla 12 de `convenciones`.
    OCR con el crate `windows` (misma versión que trae Tauri) y `Windows.Media.Ocr`, detrás de
    `#[cfg(windows)]` con una versión vacía para los demás sistemas (`services/text/ocr.rs`). El
    detector de rostros de «Foto tamaño carnet» (`Windows.Media.FaceAnalysis`) va igual
    (`services/id_photo/face.rs`). Notificaciones con `tauri-winrt-notification` (el plugin de
    notificaciones no avisa del clic en escritorio): `services/notify.rs`.
    HEIC/HEIF y AVIF (`services/image/heif/`): `decode::decode` los manda ahí. `container.rs` lee las
    cajas (imagen principal, mosaico, `irot`/`imir`, `clap`, `colr`, EXIF) sin decodificar; los píxeles
    los da Windows (`wic.rs`, `Windows.Graphics.Imaging` con orientación y color a sRGB) y, si no
    puede, el `ffmpeg.exe` descargado (`ffmpeg.rs`, a 16 bits), al que Glup pone derecho y pasa a sRGB
    (`colour.rs`: nclx o perfil ICC de matriz, como Display P3). Las pruebas usan `fixtures/heif`.
    `image/metadata.rs` vuelve a escribir la fecha (y el GPS si «Quitar ubicación» está apagado) en
    JPG, PNG y WebP; `image/guard.rs` es la red de seguridad de «A JPG».
    «Rendimiento» (`services/performance/`): lo puro con pruebas (`apps.rs` agrupa los procesos por la
    app que los inició y dice qué está protegido: Windows, otras sesiones y Glup; `startup.rs` lee y
    escribe la marca de StartupApproved). Los procesos salen de **una** llamada
    (`NtQuerySystemInformation`, como el Administrador de tareas) y solo se abre un proceso nuevo para
    leer su ruta; una lectura cuesta unos 10 ms de procesador (la prueba lo mide). «Cerrar» manda
    `WM_CLOSE` a sus ventanas y espera; forzar (`TerminateProcess`) solo si se pide después.
    El tiempo encendida sale del reloj de energía de Windows (`PowerClock` en `system.rs`:
    `QueryInterruptTime` y `LastWakeTime`), no del registro de eventos: cuenta desde lo último entre el
    arranque completo y la vuelta de una suspensión, hibernación o apagado con «inicio rápido».
    «Abrir al encender» (`services/startup.rs`): la entrada de `HKCU\…\Run` la escribe Glup con la ruta
    entre comillas y la elección se guarda en `settings.autostart`. `fix_entry` la repara en cada
    arranque (si el programa se movió o el desinstalador la borró) y también desde el instalador; se lee
    como activa solo si apunta a un programa que existe y el Administrador de tareas no la apagó. En
    desarrollo no se toca, salvo con `GLUP_DEV_SHELL=1`.
    «Ordenar una carpeta» (`services/folder_sort/`): lo que decide es puro y con pruebas en carpetas
    temporales (`classify.rs` lee `categories.json` con `include_str!`; `filters.rs`, `plan.rs`); mover
    es `mover.rs` (renombrar sin reemplazar, o copiar y comparar si cruza de disco) y deshacer,
    `journal.rs` (el registro en `orden/` de la carpeta de datos, con un `.log` que crece archivo por
    archivo; al iniciar, `spawn_recovery` recupera los que quedaron sin terminar). El último plan vive
    en `FolderSortState`: solo él se puede mover, una vez.
    «Copiar texto de la pantalla» (`services/screen_text/`): la captura por monitor con GDI
    (`BitBlt`), solo en memoria. El texto
    copiado va a `history.json` como línea con `text` (`history::text_entry`), salvo que
    `screen_text_history_off` lo apague. Lo que decide (recorte, monitor bajo el cursor,
    palabras) es puro en `region.rs` y `mod.rs`, con pruebas.
    **Atajos globales** (`services/shortcuts.rs`): `tauri-plugin-global-shortcut` (Apache-2.0 o MIT),
    registrados y cambiados solo desde Rust, uno por `ShortcutTarget` («Copiar texto de la
    pantalla» Ctrl+Alt+Shift+T, «Portapapeles» Ctrl+Alt+Shift+H, «Abrir y cerrar Glup»
    Ctrl+Alt+Shift+G); `dispatch` sabe cuál se presionó.
    Dos atajos de Glup nunca comparten teclas (`clash`). Si al arrancar otro programa tiene uno, una
    notificación (`notify::alert`, aunque las de tareas estén apagadas) lleva a Ajustes.
    **Portapapeles** (`services/clipboard/`): apagado hasta que la persona lo activa. Escucha con
    `AddClipboardFormatListener` en una ventana solo de mensajes (`watcher.rs`), nunca con un
    temporizador. Antes de leer el contenido decide si lo guarda (`privacy::keep`): no si Windows lo
    marca como privado (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`
    = 0, `CanUploadToCloudClipboard` = 0), si viene de un programa excluido en Ajustes o si lo copió
    Glup mismo (el dueño del portapapeles es su proceso). Todo se cifra con DPAPI de la cuenta de
    Windows (`crypt.rs`) en `clipboard/` de la carpeta de datos: la lista en un archivo y cada imagen
    y su miniatura en otro (`storage.rs`). La lista es pura (`store.rs`: repetidos suben arriba,
    límite con los fijados a salvo, búsqueda sin tildes) y la imagen va y vuelve como DIB
    (`dib.rs`), con un tamaño máximo. Escribir el portapapeles (texto, imagen) es `clipboard/write.rs`.
    «Pasar audio a texto»: whisper.cpp enlazado con `whisper-rs` en Glup para el procesador, y la
    tarjeta de video en un **programa aparte**, `glup-voz.exe` (`voz/`, whisper-rs con `vulkan`): Glup
    no enlaza Vulkan (abre sin `vulkan-1.dll`) y un driver roto solo cierra ese programa. Hablan por
    líneas JSON (`services/transcribe/gpu.rs`); si falla al cargar o a mitad del audio, ese audio se
    escucha con el procesador y la tarjeta queda como «no usar» con su versión de driver en
    `settings.json` (`device.rs`, puro y con pruebas) hasta que el driver cambie. `glup-voz` se compila
    aparte (`pnpm voz:build`; juntos, Cargo uniría las features) y va como sidecar en release.
    Compilar whisper.cpp pide CMake y LLVM (libclang); `glup-voz`, además, el Vulkan SDK. La sesión del
    modelo (en el procesador y en la tarjeta) vive en `services/transcribe/engine.rs` y se libera tras
    5 minutos sin uso; cancelar usa `set_abort_callback` con una bandera, no `set_abort_callback_safe`
    (en whisper-rs 0.16 convierte mal el puntero).
15. **Pruebas.** `#[cfg(test)] mod tests` en el mismo archivo, o `tests.rs` en las áreas con carpeta.
    Los archivos de prueba (imágenes, PDFs, ZIP) se generan por código en una carpeta temporal y se
    borran al terminar. Lo que verifica calidad visual compara contenido (por ejemplo error medio
    por canal), no solo el peso.
16. **Formato manual** (sin `cargo fmt`), 4 espacios, constantes y brazos de `match` alineados,
    comentarios esenciales en inglés.

## Cómo se ve un comando

```rust
#[tauri::command]
pub async fn run_action(app: AppHandle, request: ActionRequest) -> Result<ActionReport, String> {
    let task = request.task_id.clone();

    if let Some(task) = &task {
        tasks::start(&app, task, &request.action_id);
    }

    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || actions::run(&worker, request))
        .await
        .map_err(|error| error.to_string())
        .and_then(|result| result);

    if let Some(task) = &task {
        tasks::finish(&app, task, &result);
    }

    result
}
```

## Espacio en disco

- `[profile.dev]` usa `debug = "line-tables-only"` solo para nuestro crate: los errores muestran
  archivo y línea. Las dependencias van sin información de depuración
  (`[profile.dev.package."*"] debug = false`), así que `target` no guarda un `.pdb` por crate. Los
  crates de imagen, `ort`, `whisper-rs-sys` y los de las descargas (`sha2`, `rustls`, `ring`,
  `flate2`, `zlib-rs`) siguen con `opt-level = 3`.
- **Nunca se compila en release en local** (`cargo build --release`, `cargo test --release`,
  `tauri build`) salvo que la persona lo pida: el instalador lo arma el workflow de Release.
- **Se conserva la compilación incremental**: `cargo clean` hace que `tauri dev` compile todo de cero.
  Al terminar una tarea en la que se compiló se corre `pnpm sweep` (`scripts/sweep-target.ps1`):
  borra las carpetas de `target/<perfil>/build/<crate>/<hash>` y de `target/<perfil>/incremental`
  que no se usaron en 3 días (último acceso o escritura de sus archivos: Cargo lee la huella de cada
  crate en cada compilación) y dice cuánto liberó; `pnpm sweep:dry` solo lista. `cargo-sweep` no
  sirve: busca `debug/deps` y `.fingerprint`, que Cargo ya no usa. `cargo clean` (todo `target`) solo
  si quedan menos de 20 GB libres en C:. Antes de limpiar se corre `pnpm dev:stop`, porque el
  `glup.exe` de `target` y `tauri dev` bloquean sus archivos (el script no corre mientras Cargo compila).
- **Procesos: solo los de desarrollo, por ruta.** `pnpm dev:stop` (`scripts/stop-dev.ps1`) cierra los
  `glup.exe`/`glup-voz.exe` cuyo ejecutable está en `apps/desktop/src-tauri/target/` y el `pnpm dev`
  de este repo (`-DryRun` solo lista). Nunca se cierra un proceso por su nombre (`glup*`): el Glup
  instalado por la persona (en `AppData\Local`, donde lo deja el instalador) se llama igual.
- El crate es solo `rlib` (sin `staticlib` ni `cdylib`, que son para iOS y Android) y sin doctests,
  y `main.rs` no tiene binario de prueba (`test = false`): cada compilación arma solo lo que se usa.
- Al terminar una tarea no quedan copias del proyecto (worktrees, clones), carpetas de compilación
  extra (otro `CARGO_TARGET_DIR`) ni archivos temporales pesados.

## Checklist de un cambio en Rust

- [ ] Comando delgado, registrado en `lib.rs` y con su nombre en `events.ts`.
- [ ] Trabajo pesado fuera del hilo principal, con progreso y cancelación si tarda.
- [ ] Sin `unwrap`/`expect` fuera de pruebas; errores visibles en español.
- [ ] Ningún original modificado; nombres de salida con `naming.rs`.
- [ ] Pruebas con archivos generados en una carpeta temporal.
- [ ] `cargo check` y `cargo test` sin errores ni warnings.
- [ ] `pnpm sweep` al terminar si se compiló (`cargo clean` solo con menos de 20 GB libres
      en C:); nada compilado en release salvo pedido; sin copias del proyecto ni carpetas de
      compilación extra.
