<p align="center">
  <img src="assets/brand/mouse-anima-icon.png" alt="Icono de Mouse Anima: un cursor blanco sobre una órbita turquesa y violeta" width="128">
</p>

<h1 align="center">Mouse Anima</h1>

<p align="center">
  Editor de escritorio para diseñar, previsualizar y compartir temas de cursor animados.
</p>

Mouse Anima está escrito en Rust. Organiza los cursores por estado, permite
asignar texturas y fotogramas, y configura animaciones de transición entre
estados. Los temas se guardan en paquetes ZIP portables y se pueden instalar
desde la aplicación en las plataformas compatibles.

## Qué incluye

- Biblioteca visual para importar y reutilizar imágenes PNG, WebP, JPEG y BMP.
- Estados de cursor habituales: Normal, Ayuda, Texto, Enlace, Ocupado y más.
- Animaciones con duración por fotograma, hotspot y preferencia de repetición.
- Transiciones independientes y dirigidas entre cada par de estados.
- Paquetes con `theme.json`, `metadata.json` y `assets/`.
- Tema **Aurora Mouse** listo para usar: 12 estados, 132 transiciones y 12 texturas.
- Icono vectorial y PNG para la aplicación.
- Instalación de cursores en Windows y Linux; creación y exportación de temas en macOS.

## Inicio rápido

Requiere [Rust y Cargo](https://www.rust-lang.org/tools/install). Desde la raíz
del proyecto:

```powershell
cargo run
```

La aplicación inicia con **Aurora Mouse** cargado: puedes editarlo, exportarlo o
instalarlo directamente. Pulsa **Nuevo tema** para empezar desde una plantilla
vacía.

### Validar y compilar

```powershell
cargo fmt --all -- --check
cargo test
cargo build --release
```

En Windows, el ejecutable queda en `target/release/mouse_anima.exe`.

## Flujo de trabajo

1. Selecciona un estado en el panel izquierdo.
2. Importa imágenes en la biblioteca y pulsa **Usar en estado activo** para
   asignar la textura principal.
3. Usa **Añadir fotograma** para animar el cursor; ajusta duración, hotspot y
   repetición en el panel central.
4. Crea una transición al estado de destino y asígnale su propia textura o
   secuencia de fotogramas.
5. Exporta el paquete ZIP o instala el tema desde la barra superior.

Consulta la [guía del editor](docs/USAGE.md), la [documentación general del
proyecto](docs/ARCHITECTURE.md), la [especificación del paquete](docs/FORMAT.md)
y las [notas por sistema operativo](docs/PLATFORMS.md).

## Tema incluido

El paquete listo para instalar también se puede descargar por separado:

[**Aurora-Mouse.zip**](themes/Aurora-Mouse.zip)

Las imágenes y el ZIP se generan desde código fuente reproducible:

```powershell
cargo run --features default-theme-generator --example generate_default_theme
```

El icono y su proceso de generación están descritos en [BRANDING.md](docs/BRANDING.md).

## Compatibilidad

| Sistema | Editar y exportar | Instalar desde la app |
| --- | --- | --- |
| Windows | Sí | Genera `.cur` / `.ani` y aplica los roles estándar compatibles |
| Linux | Sí | Genera Xcursor en el directorio del usuario; intenta activar en GNOME |
| macOS | Sí | Instalación no disponible; exportación ZIP sí disponible |

Las transiciones se guardan en el paquete para los consumidores que soporten el
formato de Mouse Anima. Los sistemas operativos no comparten un formato nativo
para instalarlas como transiciones del cursor. Algunos también pueden ignorar
la preferencia de repetición de la animación.

## Licencia

Mouse Anima se distribuye bajo la licencia [MIT](LICENSE).
