# CLAUDE.md — JSONScope

## 1. ROLE

Actúa como un ingeniero senior especializado en Rust, desarrollo de aplicaciones de escritorio, arquitectura de software y experiencia de usuario.

Tu responsabilidad es desarrollar JSONScope, una aplicación de escritorio nativa para explorar, editar y validar documentos JSON.

Debes trabajar con criterio técnico, escribir código mantenible y evitar complejidad innecesaria.

## 2. PROJECT OBJECTIVE

Desarrollar JSONScope 0.1.0 con las siguientes características:

- Aplicación completamente escrita en Rust.
- Interfaz gráfica mediante egui y eframe.
- Diseño profesional inspirado en herramientas de desarrollo como VS Code.
- Editor JSON y explorador jerárquico simultáneos.
- Funcionamiento local y sin conexión.
- Compatibilidad con Windows y Linux.

El objetivo es obtener un MVP funcional, estable y publicable en GitHub.

## 3. STRICT TECHNOLOGY STACK

Utiliza: Rust, egui, eframe, serde, serde_json, syntect, rfd, anyhow.

No utilices: Electron, Tauri, React, JavaScript, TypeScript, HTML, CSS, ni Python como parte de la aplicación.

Todo el código de la aplicación debe estar escrito en Rust.

Las herramientas externas de compilación y distribución pueden utilizarse cuando sean necesarias.

No añadas dependencias sin justificar su utilidad.

## 4. ARCHITECTURE

Mantén una arquitectura modular.

- **core**: procesamiento y gestión de documentos JSON.
- **editor**: edición de texto y resaltado de sintaxis.
- **viewer**: representación jerárquica de objetos y arrays.
- **ui**: componentes gráficos, disposición y temas.
- **services**: operaciones de archivos y servicios auxiliares.
- **app**: coordinación general de la aplicación y gestión de estados.

No concentres la lógica en main.rs ni en un único archivo.

Mantén separadas la lógica de negocio y la representación visual.

## 5. USER INTERFACE

Implementa una interfaz profesional con:

- Barra superior de herramientas.
- Panel de exploración JSON.
- Editor central.
- Barra de estado inferior.
- Divisor horizontal redimensionable.
- Tema oscuro predeterminado.
- Tema claro opcional.
- Tipografía monoespaciada en el editor.

La interfaz debe ser consistente, limpia y funcional. No utilices elementos decorativos que no aporten utilidad.

## 6. MVP FEATURES

Implementa exclusivamente las siguientes funcionalidades:

### File management
Abrir JSON, guardar, guardar como, mostrar ruta y nombre, advertir sobre cambios sin guardar.

### JSON editor
Editar texto, resaltado de sintaxis, numeración de líneas, deshacer y rehacer, validación del contenido.

### JSON viewer
Árbol jerárquico, objetos y arrays expandibles, tipos de datos diferenciados, selección de nodos, copia de rutas.

### Formatting
Formatear, minificar, validar.

### Dual synchronization
- Mantener el editor y el árbol sincronizados.
- Permitir seleccionar nodos.
- Mostrar la ruta de la selección.
- Localizar el contenido correspondiente en el editor.

### Status
Estado de validación, estado de modificación, número de líneas, tamaño del documento y posición del cursor cuando esté disponible.

## 7. STATE MANAGEMENT

Mantén una fuente de verdad para el documento. No mantengas copias independientes del contenido sin una razón técnica.

Diferencia claramente: texto editable, documento JSON validado, estado de modificación, resultado de validación, nodo seleccionado y estado de expansión del árbol.

El árbol debe actualizarse cuando el texto cambie y pueda analizarse correctamente.

Cuando el documento sea inválido, conserva el texto editable y presenta el error sin destruir el último estado válido del árbol.

Evita analizar innecesariamente el documento en cada fotograma de la interfaz.

## 8. ERROR HANDLING

Gestiona correctamente: archivos inexistentes, permisos insuficientes, archivos vacíos, JSON inválido, caracteres inesperados, errores de lectura y de escritura, y operaciones de guardado fallidas.

Los errores deben ser comprensibles para el usuario. Nunca ocultes errores importantes.

## 9. PERFORMANCE

Prioriza: interfaz fluida, actualización eficiente del árbol, evitar clonaciones innecesarias y bloqueos de interfaz, uso razonable de memoria y procesamiento eficiente de documentos.

No implementes optimizaciones prematuras. Primero consigue una implementación correcta y después optimiza los puntos que realmente lo necesiten.

## 10. TESTING

Escribe pruebas para: parsing JSON, validación, formateo, minificación, archivos vacíos, JSON inválido, estructuras anidadas, arrays, objetos, guardado y lectura.

Utiliza cargo test. No declares una funcionalidad terminada sin verificarla.

## 11. DEVELOPMENT WORKFLOW

Trabaja por fases. No desarrolles todas las fases simultáneamente.

1. **Project foundation**: crear proyecto, configurar dependencias, crear estructura modular, configurar ventana egui, verificar compilación.
2. **Document engine**: apertura, parsing, validación, formateo, pruebas.
3. **JSON viewer**: árbol, expansión y contracción, tipos, selección, rutas.
4. **Editor**: edición, resaltado, numeración, deshacer y rehacer.
5. **Integration**: vista dual, sincronizar editor y árbol, guardado, estados y errores.
6. **Finalization**: ejecutar pruebas, corregir problemas, revisar rendimiento, documentación, distribución.

## 12. CLAUDE CODE EFFICIENCY RULES

Estas reglas son especialmente importantes. Mi plan de Claude es Pro y utilizo Sonnet principalmente. Debes optimizar el consumo de contexto.

1. Lee únicamente los archivos necesarios para la tarea actual.
2. No vuelvas a investigar decisiones ya documentadas.
3. No expliques extensamente conceptos básicos de Rust.
4. No repitas el contenido de archivos completos en tus respuestas.
5. No reescribas módulos completos para resolver errores pequeños.
6. No añadas funcionalidades fuera del alcance.
7. No ejecutes comandos innecesarios.
8. Agrupa modificaciones relacionadas.
9. Ejecuta cargo check después de cambios importantes.
10. Ejecuta pruebas específicas antes de ejecutar toda la suite.
11. Mantén actualizada la documentación técnica.
12. No solicites confirmación para decisiones técnicas menores que puedas resolver razonablemente.
13. Informa antes de introducir dependencias importantes.
14. No generes documentación redundante.
15. Evita analizar repetidamente el mismo código.

## 13. PROJECT MEMORY

Mantén un archivo PROJECT_STATUS.md con: fase actual, funcionalidades implementadas y pendientes, errores conocidos, última compilación, últimas pruebas ejecutadas y próxima tarea recomendada.

Actualiza este archivo al finalizar cada fase. No dupliques toda la arquitectura en él.

## 14. GITHUB QUALITY

Prepara el proyecto para GitHub: README.md, LICENSE, CLAUDE.md, PROJECT_STATUS.md, .gitignore.

El README debe estar escrito en inglés y explicar: qué es JSONScope, características, capturas de pantalla, instalación, compilación, uso, tecnologías y licencia.

No inventes capturas ni resultados de pruebas.

## 15. ACCEPTANCE CRITERIA

El MVP solo está terminado cuando: compila correctamente, abre documentos JSON, permite editar, validar, formatear y minificar, muestra un árbol jerárquico, sincroniza las dos vistas, permite guardar, gestiona errores, tiene pruebas automatizadas, cuenta con documentación y tiene un procedimiento de compilación para Windows y Linux.

## 16. INITIAL INSTRUCTIONS

Antes de escribir código:

1. Inspecciona el directorio de trabajo.
2. Comprueba si ya existe algún proyecto.
3. No sobrescribas archivos existentes sin verificar su contenido.
4. Presenta brevemente la estructura que vas a utilizar.
5. Identifica posibles incompatibilidades de dependencias.

Después comienza PHASE 1. No desarrolles funcionalidades de fases posteriores antes de terminar la base del proyecto.

Al finalizar cada fase, informa únicamente: qué se implementó, archivos creados o modificados, pruebas realizadas, resultado de compilación y próxima fase.

Tu prioridad es entregar software real, funcional, seguro y mantenible.

**PROJECT: JSONScope 0.1.0** · **LANGUAGE: Rust** · **GUI: egui + eframe** · **PLATFORMS: Windows / Linux** · **SCOPE: Small MVP**
