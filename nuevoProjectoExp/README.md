# Inventario de Taller (Experimental: Rust + GPUI)

> **Nota sobre el proyecto**: Este repositorio es un **proyecto experimental** desarrollado para explorar y evaluar la construcción de aplicaciones de escritorio 100% nativas en **Rust** utilizando **GPUI** (el motor gráfico acelerado por GPU creado por el equipo del editor [Zed](https://zed.dev)) junto con `gpui-component`, sin depender de tecnologías web (sin HTML, CSS, JavaScript ni WebViews como Electron o Tauri).

---

## ¿Qué hace la aplicación?

Es un sistema de escritorio liviano y de respuesta instantánea pensado para la **gestión de inventario, control de stock y consulta rápida de precios en un taller**:

1. **Panel de Indicadores (KPIs) en Tiempo Real**:
   * Cantidad total de artículos registrados y suma de unidades físicas.
   * Valorización económica total del inventario (`$`).
   * Contador de alertas de **productos en faltante** (cuyo stock actual es igual o menor al stock mínimo configurado) y artículos agotados (`stock = 0`).

2. **Catálogo con Búsqueda Instantánea y Filtros**:
   * Búsqueda en vivo mientras se escribe por **Código/SKU, Nombre/Descripción, Categoría o Ubicación/Estante**.
   * Filtros rápidos por categoría (*Herramientas, Insumos, Tornillería, Lubricantes, Electricidad, Repuestos*, etc.).
   * Modo de vista rápida **"Solo Faltantes"**.
   * Semáforo visual en cada fila:
     * **Verde**: Stock normal.
     * **Amarillo**: Stock bajo / en alerta de reposición (`stock <= stock_minimo`).
     * **Rojo**: Producto agotado (`stock == 0`).

3. **Cotizador / Consulta Rápida de Precios y Salida de Taller**:
   * Permite seleccionar múltiples productos de la tabla para armar un presupuesto o consulta rápida frente a un cliente o trabajo.
   * Calcula subtotales por cantidad, alerta si la cantidad solicitada supera el stock disponible y muestra el **Total General**.
   * Botón para **confirmar la salida y descontar automáticamente las unidades del stock** en un solo clic.

4. **ABM Completo de Productos (Alta, Baja y Modificación)**:
   * Creación, edición y eliminación de productos con persistencia local inmediata.
   * Botones rápidos `-1` y `+1` en cada fila para ajustes directos de stock.

5. **Exportación a PDF de Faltantes (Orden de Reposición)**:
   * Genera de forma nativa un documento PDF (`reporte_faltantes_taller.pdf`) en formato A4 con todos los productos que necesitan reposición, indicando stock actual, stock mínimo, cantidad sugerida a pedir y costo total estimado de reposición.

6. **Ajustes de Interfaz**:
   * Selector de **Tema Oscuro / Tema Claro** en vivo.
   * Controles de escala tipográfica (`A-` / `A+`) en la barra superior y ajuste automático `GPUI_X11_SCALE_FACTOR=1.0` para monitores Linux X11.

---

## Stack Tecnológico (Experimental)

| Componente | Crate / Tecnología | Rol en la aplicación |
| :--- | :--- | :--- |
| **Lenguaje** | **Rust (Edition 2024)** | 100% del código (lógica, base de datos, PDF e interfaz gráfica). |
| **Motor Gráfico (UI)** | **`gpui` (`0.2.2`)** | Renderizado nativo acelerado por GPU (Vulkan / Wayland / X11). |
| **Componentes UI** | **`gpui-component` (`0.5.x`)** | Inputs, botones, etiquetas, temas y scrollbars sobre GPUI. |
| **Base de Datos** | **`rusqlite` (`bundled`)** | Motor SQLite compilado dentro del binario (`inventario_taller.db`). |
| **Generador PDF** | **`printpdf`** | Creación nativa del reporte A4 de faltantes sin dependencias externas. |

---

## Estructura del Proyecto

* `src/main.rs`: Punto de entrada de GPUI, configuración de ventana/escala X11, estado reactivo de la aplicación, tabla de productos, cotizador y formularios.
* `src/db.rs`: Esquema de base de datos SQLite, operaciones CRUD y carga automática de datos de prueba iniciales (*seed*) cuando la base está vacía.
* `src/pdf.rs`: Lógica de generación y maquetación del archivo PDF de faltantes.
* `build.rs`: Script de construcción que resuelve automáticamente el enlace con `libxkbcommon-x11.so.0` en entornos Linux.
* `vendor_xattr/`: Parche local de compatibilidad para `xattr` con versiones recientes de `libc` en Linux.

---

## Cómo clonar y ejecutar

### Requisitos previos en Linux
Tener instalado el toolchain de Rust (`rustup`, `cargo`) y las librerías gráficas estándar de X11/Wayland (`libxcb`, `libxkbcommon`, `libxkbcommon-x11`, `libfontconfig`, `libfreetype`).

### Ejecución en modo desarrollo
```bash
git clone <URL_DEL_REPOSITORIO>
cd nuevoProjectoExp
cargo run
```
*(Nota: La primera compilación descargará y compilará el árbol de dependencias de GPUI y puede demorar algunos minutos; las compilaciones posteriores toman solo ~4 segundos. Al iniciar por primera vez se creará automáticamente la base `inventario_taller.db` con 12 artículos de prueba).*

### Ejecutar tests (Base de datos + Generación de PDF)
```bash
cargo test
```

### Compilar binario optimizado para producción
```bash
cargo build --release
```
El ejecutable final optimizado y sin símbolos de depuración se generará en `target/release/inventario_taller`.
