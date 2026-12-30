# Icono de Mouse Anima

El icono combina un cursor blanco, una órbita turquesa y destellos sobre un
fondo índigo. El cursor representa la edición; la órbita y los destellos
representan la animación.

- Vector fuente: [`assets/brand/mouse-anima-icon.svg`](../assets/brand/mouse-anima-icon.svg)
- PNG de 128 × 128: [`assets/brand/mouse-anima-icon.png`](../assets/brand/mouse-anima-icon.png)
- La ventana de la aplicación genera el icono con las mismas primitivas
  vectoriales rasterizadas a través de `src/artwork.rs`.

Para regenerar el PNG y el tema de muestra, ejecuta desde la raíz:

```powershell
cargo run --features default-theme-generator --example generate_default_theme
```
