# PROJECT_STATUS — JSONScope 0.1.0

## Fase actual
Fase 4 (editor) completada el 2026-12-31. Siguiente: fase 5.

## Implementado
- Fase 1: proyecto, módulos, ventana con paneles y tema oscuro.
- `core`: parsing, validación con línea y columna, formateo, minificación, estado del documento y último árbol válido.
- `services::files`: lectura y guardado atómico, BOM, errores comprensibles.
- Botón "Open…" y Ctrl+O con diálogo en otro hilo; ruta y estado de validación visibles.
- `viewer`: árbol con expansión, tipos, selección, ruta JSONPath y copia de ruta. Solo dibuja las filas visibles.
- `editor`: edición, resaltado (hasta 200 KB; más, texto plano), números de línea, Ctrl+Z / Ctrl+Y con historial por documento.

## Pendiente
Fases 5 y 6 (ver CLAUDE.md). En la fase 5: botones de guardar, formatear y minificar (la lógica ya existe), advertencia de cambios sin guardar (hoy abrir otro archivo o cerrar descarta los cambios), estado de modificación, líneas, tamaño y cursor, localizar el nodo en el editor, tema claro. LICENSE: falta elegir licencia.

## Decisiones técnicas
- `serde_json`: `preserve_order` (no reordenar claves) y `arbitrary_precision` (no alterar números).
- `syntect` con `default-fancy`: evita compilar la librería C Oniguruma.
- `rfd` por defecto usa XDG portal en Linux (sin GTK); requiere un portal instalado en el escritorio.
- Formateo y minificación solo cambian espacios sobre el texto: no se pierden claves duplicadas, números ni escapes.
- La interfaz de la aplicación está en inglés.
- El módulo `core` se referencia como `crate::core` para no confundirlo con la crate `core` de Rust.

## Errores conocidos
- El árbol muestra una sola vez las claves duplicadas (el texto las conserva).
- Árbol, editor y diálogo de apertura no se han probado a mano.
- Lectura, análisis y maquetado del texto ocurren en el hilo de la interfaz, y el historial de deshacer guarda copias completas: medir con archivos grandes en la fase 6.

## Última compilación
2026-12-31, Linux x86_64: `cargo build` y `cargo clippy --all-targets` correctos; la ventana arrancó (X11).
Windows: sin verificar.

## Últimas pruebas
`cargo test`: 26 correctas (11 en `tests/document.rs`, 3 en `tests/editor.rs`, 7 en `tests/files.rs`, 5 en `tests/viewer.rs`).

## Próxima tarea
Fase 5: sincronización, guardado, estados y errores.
