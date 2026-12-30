# Documentación general del proyecto

Este documento describe cómo se organiza Mouse Anima y cómo fluye un tema desde
la interfaz hasta un paquete ZIP o un cursor instalado en el sistema.

## Estructura

```text
mouse_anima/
├── assets/
│   └── brand/                  # Fuentes y exportaciones del icono
├── docs/                       # Guías de uso, formato y plataforma
├── examples/
│   └── generate_default_theme.rs
├── src/
│   ├── main.rs                 # Inicio de eframe y configuración de la ventana
│   ├── ui.rs                   # Estado del editor y widgets de egui
│   ├── theme.rs                # Esquema JSON y validación del dominio
│   ├── package.rs              # Importación, exportación y lectura de texturas
│   ├── platform.rs             # Conversión e instalación por sistema operativo
│   └── artwork.rs              # Icono de aplicación e imágenes del tema inicial
└── themes/
    ├── Gatito-Negro.zip        # Tema de gato predeterminado de la aplicación
    └── Aurora-Mouse.zip        # Tema adicional
```

## Responsabilidades y flujo

### Inicio y presentación

`main.rs` crea la ventana nativa de `eframe`, configura el tamaño mínimo y
obtiene el icono desde `artwork.rs`. Luego construye `ThemeEditor`, declarado en
`ui.rs`.

`ui.rs` conserva el estado de trabajo: documento del tema, metadata, recursos
importados y selecciones actuales. La interfaz edita el modelo del tema, muestra
previsualizaciones y llama a `package` o `platform` para las operaciones de
archivos.

### Modelo del tema

`theme.rs` contiene estructuras serializables para `Theme`, `Cursor`,
`Animation`, `Frame`, `Transition` y `Metadata`. La validación comprueba versión,
roles, existencia de fotogramas y referencias a texturas antes de guardar o
instalar. La estructura JSON se documenta en [FORMAT.md](FORMAT.md).

### Paquetes y recursos

`package.rs` escribe y lee el ZIP con `theme.json`, `metadata.json` y archivos
bajo `assets/`. Valida rutas relativas y limita el tamaño descomprimido y las
dimensiones de imágenes para rechazar paquetes peligrosos o excesivos. La
importación desde memoria permite cargar el ZIP predeterminado, incluido en el
ejecutable, sin depender de una ruta de instalación.

### Instalación por plataforma

`platform.rs` valida el modelo antes de convertir texturas:

- Windows genera cursores estáticos `.cur` o animados `.ani` y aplica los roles
  reconocidos para el usuario actual.
- Linux escribe archivos Xcursor y solicita a GNOME la activación del tema.
- macOS permite editar y exportar; la instalación del cursor del sistema no está
  disponible.

La instalación del sistema no puede representar por igual todas las opciones
del formato portable. Consulta [PLATFORMS.md](PLATFORMS.md).

### Icono y tema de inicio

`artwork.rs` dibuja el icono y las texturas del gato predeterminado con
primitivas rasterizadas; `assets/brand/` conserva el icono exportado y el SVG
fuente. `examples/generate_default_theme.rs` crea el ZIP con sus estados,
animaciones y transiciones. Al regenerarlo, el ejemplo importa el archivo
producido para comprobarlo antes de terminar.

## Dependencias principales

- **eframe / egui:** ventana de escritorio e interfaz.
- **image:** decodificar imágenes y generar PNG.
- **serde / serde_json:** modelo JSON del tema y metadata.
- **zip:** empaquetar y leer los temas.
- **rfd:** diálogos nativos para abrir, guardar e importar imágenes.
- **dirs:** directorios de datos del usuario para instalación.
- **windows-sys:** registro y notificación de cambios del cursor en Windows.
- **anyhow:** contexto y propagación de errores.

## Comprobaciones de desarrollo

```powershell
cargo fmt --all -- --check
cargo test
cargo build --release
cargo run --features default-theme-generator --example generate_default_theme
```

Las pruebas validan temas, rutas seguras, ciclo de importación/exportación y el
ZIP predeterminado. El generador requiere la característica
`default-theme-generator` para no incluir código de generación en el binario
normal.
