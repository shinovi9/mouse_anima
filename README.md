# Mouse Anima

Editor de escritorio, escrito en Rust, para crear paquetes de temas de cursor
con estados, texturas, animaciones y transiciones. El flujo de trabajo se centra
en elegir un estado, asignar una imagen y definir qué imagen aparece al cambiar
a otro estado.

## Funciones

- Biblioteca visual de imágenes con previsualización y asignación rápida.
- Estados de cursor comunes, como Normal, Texto, Enlace, Ocupado y Redimensionar.
- Fotogramas animados con duración y punto activo (hotspot) configurables.
- Transiciones independientes entre cada par de estados.
- Paquetes `.zip` portables con `theme.json`, `metadata.json` y `assets/`.
- Tema listo para instalar **Aurora Mouse**, incluido con 12 estados y
  transiciones configuradas entre todos los pares.
- Instalación en Windows y Linux; exportación disponible también en macOS.

## Empezar

Necesitas Rust y Cargo. Desde la raíz del proyecto:

```powershell
cargo run
```

Para validar y compilar:

```powershell
cargo fmt --all -- --check
cargo test
cargo build --release
```

El ejecutable de Windows se genera en `target/release/mouse_anima.exe`.

## Crear un tema

1. Añade o cambia el nombre del tema en la barra superior.
2. Al iniciar, Aurora Mouse ya está cargado. Puedes instalarlo inmediatamente,
   o usar **Nuevo tema** para empezar desde cero.
3. Selecciona un estado del panel izquierdo.
4. Pulsa **Importar imágenes** y elige texturas PNG, WebP, JPEG o BMP.
5. En la biblioteca de la derecha, pulsa **Usar en estado activo** para asignar
   la textura principal. Usa **Añadir fotograma** para crear una animación.
6. Ajusta la duración, el punto activo y la repetición en el panel central.
7. Crea una transición eligiendo un estado de destino; selecciona esa transición
   y asígnale su textura o fotogramas desde la biblioteca.
8. Exporta el paquete `.zip`, o instala el tema en el sistema si la plataforma lo
   permite.

El paquete de inicio se encuentra en [`themes/Aurora-Mouse.zip`](themes/Aurora-Mouse.zip).
Su fuente gráfica se puede regenerar con
`cargo run --features default-theme-generator --example generate_default_theme`.

Consulta la [guía del editor](docs/USAGE.md), el [formato del tema](docs/FORMAT.md)
y las [notas por plataforma](docs/PLATFORMS.md).

## Estado por plataforma

| Sistema | Editar y exportar | Instalar desde la app |
| --- | --- | --- |
| Windows | Sí | Archivos `.cur` / `.ani` y aplicación de roles estándar compatibles |
| Linux | Sí | Temas Xcursor en el directorio del usuario; intento de activación en GNOME |
| macOS | Sí | No disponible; se puede exportar el paquete |

Las transiciones se guardan en el formato de Mouse Anima para consumidores que
las interpreten. Los sistemas operativos no comparten un formato nativo para
instalarlas como transiciones del cursor. La repetición también puede estar
limitada por el formato nativo del sistema.

## Licencia

Este repositorio aún no declara una licencia. Consulta al autor antes de
redistribuir o incorporar el código en otros proyectos.
