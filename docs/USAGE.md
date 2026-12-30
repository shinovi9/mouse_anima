# Guía del editor

La ventana se divide en cuatro zonas:

1. **Barra superior:** nombre del tema y acciones Nuevo, Abrir ZIP, Instalar y
   Exportar.
2. **Estados (izquierda):** selecciona el comportamiento que vas a configurar.
   Añade estados comunes desde el selector y elimina los que no necesites.
3. **Editor (centro):** previsualiza la textura asignada, ajusta sus fotogramas
   y define las transiciones hacia otros estados.
4. **Texturas (derecha):** importa imágenes y reutilízalas en varios estados o
   transiciones.

Al abrir la aplicación se carga **Michito Nocturno**, un tema de gato negro con
ojos verdes y animaciones de caminata, parpadeo y toque de patita. Puedes
instalarlo de inmediato o usarlo como punto de partida. El ZIP se incluye en
[`themes/Gatito-Negro.zip`](../themes/Gatito-Negro.zip).

Haz clic en cualquier control de la ventana para mostrar la animación de toque
en la previsualización. La acción se guarda como estado `click` y como
transiciones en el paquete. Los temas de cursor del sistema no tienen una señal
estándar para detectar cada clic; por eso el efecto de patita se muestra en la
app, no en todo el escritorio.

## Texturas y animaciones

**Usar en estado activo** establece la imagen principal. **Añadir fotograma**
agrega esa imagen al final de la animación existente. Cada fotograma tiene:

- **Duración:** milisegundos que se muestra el fotograma.
- **Punto activo X/Y:** ubicación del hotspot respecto a la esquina superior
  izquierda de la imagen.
- **Repetir animación:** preferencia almacenada en el paquete. El cursor nativo
  del sistema puede ignorarla.

Se aceptan PNG, WebP, JPEG y BMP. Las texturas se limitan a 4096 × 4096 píxeles
y a 64 MiB al decodificarse.

## Transiciones

Las transiciones son dirigidas: `Normal → Texto` no es lo mismo que
`Texto → Normal`. Selecciona un estado de origen, elige el destino y pulsa
**Añadir**. Selecciona la transición y asigna una textura en la biblioteca.
También puedes añadir más fotogramas, editar sus duraciones y quitarlos.

## Abrir, exportar e instalar

- **Abrir ZIP:** valida el contenido y carga el tema y sus recursos.
- **Exportar tema:** crea un ZIP portátil. El formato está documentado en
  [FORMAT.md](FORMAT.md).
- **Instalar:** escribe los archivos del usuario y aplica el tema si el sistema
  lo permite. La acción requiere confirmación. Consulta [PLATFORMS.md](PLATFORMS.md).

La barra inferior informa del resultado de las acciones y de los errores.
