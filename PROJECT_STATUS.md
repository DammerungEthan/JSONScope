# PROJECT_STATUS — JSONScope 0.1.0

## Fase actual
Versión 0.1.0 publicada el 2026-12-31 (release `v0.1.0`: AppImage y .exe).

## Implementado
- Fases 1 a 4: base, motor de documentos, visor en árbol y editor.
- Fase 5: guardado, aviso de cambios sin guardar, formatear, minificar, validar, sincronización árbol → editor, barra de estado, tema claro.
- Fase 6: resaltado cacheado por línea, README con capturas, CI y binarios para Linux y Windows.

## Pendiente
- Probar a mano en Linux y Windows: diálogos, atajos, aviso al cerrar (publicado sin esta prueba).

## Decisiones técnicas
- `serde_json`: `preserve_order` (no reordenar claves) y `arbitrary_precision` (no alterar números).
- `syntect` con `default-fancy`: evita compilar la librería C Oniguruma.
- `rfd` por defecto usa XDG portal en Linux (sin GTK); requiere un portal instalado en el escritorio.
- Formateo y minificación solo cambian espacios sobre el texto: no se pierden claves duplicadas, números ni escapes.
- La interfaz de la aplicación está en inglés.
- El módulo `core` se referencia como `crate::core` para no confundirlo con la crate `core` de Rust.

## Errores conocidos
- El árbol muestra una sola vez las claves duplicadas (el texto las conserva).
- Lectura, análisis y maquetado ocurren en el hilo de la interfaz. Por pulsación: ~25 ms con 1 MB, ~130 ms con 5 MB, ~520 ms con 20 MB.

## Última compilación
2026-12-31: CI correcta en Linux (ubuntu-22.04, glibc 2.35) y Windows (CRT estático). AppImage con `packaging/linux/build-appimage.sh`.

## Últimas pruebas
`cargo test`: 41 correctas en local. Repositorio público desde el 2026-12-31.

## Próxima tarea
Prueba manual; corregir lo que aparezca en 0.1.1.
