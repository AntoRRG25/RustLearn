mod db;
mod pdf;

use db::{Database, Producto};
use gpui::{
    App, AppContext as _, Application, Bounds, Context, Entity, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Subscription, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowOptions, div, prelude::FluentBuilder as _, px, rgb, size,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, PixelsExt as _, Root, Selectable as _, Sizable as _,
    StyledExt as _, Theme, ThemeMode, TitleBar,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement as _,
    tag::Tag,
    v_flex,
};
use std::path::PathBuf;

#[derive(Clone, Debug)]
struct ItemConsulta {
    producto_id: i64,
    cantidad: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelDerecho {
    ConsultaPrecios,
    FormularioProducto,
}

pub struct InventarioApp {
    db: Database,
    productos: Vec<Producto>,

    // Búsqueda y filtros
    search_input: Entity<InputState>,
    categoria_filtro: Option<String>,
    solo_faltantes: bool,

    // Panel derecho activo
    panel_derecho: PanelDerecho,

    // Carrito de consulta de precios / presupuesto rápido
    items_consulta: Vec<ItemConsulta>,

    // Formulario de Alta / Edición de producto
    editando_id: Option<i64>,
    input_codigo: Entity<InputState>,
    input_nombre: Entity<InputState>,
    input_categoria: Entity<InputState>,
    input_precio: Entity<InputState>,
    input_stock: Entity<InputState>,
    input_stock_min: Entity<InputState>,
    input_ubicacion: Entity<InputState>,

    // Mensajes de estado (ej. PDF generado o producto guardado)
    mensaje_estado: Option<(String, bool)>,

    _subscriptions: Vec<Subscription>,
}

impl InventarioApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let db_path = PathBuf::from("inventario_taller.db");
        let db = Database::new(db_path).expect("No se pudo inicializar la base de datos SQLite");
        let productos = db.listar_productos().unwrap_or_default();

        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Buscar por código, nombre, categoría o ubicación...")
                .clean_on_escape()
        });

        let input_codigo =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ej: HER-025"));
        let input_nombre =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ej: Disco Flap 115mm Grano 80"));
        let input_categoria =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ej: Insumos"));
        let input_precio =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ej: 4500.00"));
        let input_stock = cx.new(|cx| InputState::new(window, cx).placeholder("Ej: 12"));
        let input_stock_min = cx.new(|cx| InputState::new(window, cx).placeholder("Ej: 5"));
        let input_ubicacion =
            cx.new(|cx| InputState::new(window, cx).placeholder("Ej: Estante A-2"));

        let sub_search = cx.subscribe(&search_input, |_, _, _: &InputEvent, cx| {
            cx.notify();
        });

        Self {
            db,
            productos,
            search_input,
            categoria_filtro: None,
            solo_faltantes: false,
            panel_derecho: PanelDerecho::ConsultaPrecios,
            items_consulta: Vec::new(),
            editando_id: None,
            input_codigo,
            input_nombre,
            input_categoria,
            input_precio,
            input_stock,
            input_stock_min,
            input_ubicacion,
            mensaje_estado: Some((
                "Base de datos SQLite lista. Selecciona productos para consultar precios o exportar PDF de faltantes.".to_string(),
                false,
            )),
            _subscriptions: vec![sub_search],
        }
    }

    fn recargar_productos(&mut self, cx: &mut Context<Self>) {
        if let Ok(prods) = self.db.listar_productos() {
            self.productos = prods;
        }
        cx.notify();
    }

    fn categorias_disponibles(&self) -> Vec<String> {
        let mut cats: Vec<String> = self
            .productos
            .iter()
            .map(|p| p.categoria.clone())
            .collect();
        cats.sort();
        cats.dedup();
        cats
    }

    fn productos_filtrados(&self, cx: &App) -> Vec<Producto> {
        let query = self
            .search_input
            .read(cx)
            .value()
            .to_lowercase()
            .trim()
            .to_string();

        self.productos
            .iter()
            .filter(|p| {
                if self.solo_faltantes && !p.es_faltante() {
                    return false;
                }
                if let Some(cat) = &self.categoria_filtro {
                    if &p.categoria != cat {
                        return false;
                    }
                }
                if !query.is_empty() {
                    let coincide = p.codigo.to_lowercase().contains(&query)
                        || p.nombre.to_lowercase().contains(&query)
                        || p.categoria.to_lowercase().contains(&query)
                        || p.ubicacion.to_lowercase().contains(&query);
                    if !coincide {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect()
    }

    fn abrir_nuevo_producto(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editando_id = None;
        self.input_codigo
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.input_nombre
            .update(cx, |s, cx| s.set_value("", window, cx));
        let cat_default = self
            .categoria_filtro
            .clone()
            .unwrap_or_else(|| "Herramientas".to_string());
        self.input_categoria
            .update(cx, |s, cx| s.set_value(cat_default, window, cx));
        self.input_precio
            .update(cx, |s, cx| s.set_value("0.00", window, cx));
        self.input_stock
            .update(cx, |s, cx| s.set_value("1", window, cx));
        self.input_stock_min
            .update(cx, |s, cx| s.set_value("5", window, cx));
        self.input_ubicacion
            .update(cx, |s, cx| s.set_value("Estante A-1", window, cx));
        self.panel_derecho = PanelDerecho::FormularioProducto;
        cx.notify();
    }

    fn abrir_editar_producto(
        &mut self,
        prod: &Producto,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editando_id = Some(prod.id);
        self.input_codigo
            .update(cx, |s, cx| s.set_value(prod.codigo.clone(), window, cx));
        self.input_nombre
            .update(cx, |s, cx| s.set_value(prod.nombre.clone(), window, cx));
        self.input_categoria
            .update(cx, |s, cx| s.set_value(prod.categoria.clone(), window, cx));
        self.input_precio.update(cx, |s, cx| {
            s.set_value(format!("{:.2}", prod.precio), window, cx)
        });
        self.input_stock.update(cx, |s, cx| {
            s.set_value(prod.stock.to_string(), window, cx)
        });
        self.input_stock_min.update(cx, |s, cx| {
            s.set_value(prod.stock_minimo.to_string(), window, cx)
        });
        self.input_ubicacion
            .update(cx, |s, cx| s.set_value(prod.ubicacion.clone(), window, cx));
        self.panel_derecho = PanelDerecho::FormularioProducto;
        cx.notify();
    }

    fn guardar_formulario(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let codigo = self.input_codigo.read(cx).value().trim().to_uppercase();
        let nombre = self.input_nombre.read(cx).value().trim().to_string();
        let mut categoria = self.input_categoria.read(cx).value().trim().to_string();
        if categoria.is_empty() {
            categoria = "General".to_string();
        }
        let precio_str = self
            .input_precio
            .read(cx)
            .value()
            .trim()
            .replace(',', ".");
        let stock_str = self.input_stock.read(cx).value().trim().to_string();
        let stock_min_str = self.input_stock_min.read(cx).value().trim().to_string();
        let ubicacion = self.input_ubicacion.read(cx).value().trim().to_string();

        if codigo.is_empty() || nombre.is_empty() {
            self.mensaje_estado = Some((
                "Error: El Código SKU y el Nombre del producto son obligatorios.".to_string(),
                true,
            ));
            cx.notify();
            return;
        }

        let precio: f64 = precio_str.parse().unwrap_or(0.0);
        let stock: i32 = stock_str.parse().unwrap_or(0);
        let stock_min: i32 = stock_min_str.parse().unwrap_or(1);

        match self.db.guardar_producto(
            self.editando_id,
            &codigo,
            &nombre,
            &categoria,
            precio,
            stock,
            stock_min,
            &ubicacion,
        ) {
            Ok(_) => {
                let accion = if self.editando_id.is_some() {
                    "actualizado"
                } else {
                    "creado"
                };
                self.mensaje_estado = Some((
                    format!("Producto [{}] '{}' {} con éxito.", codigo, nombre, accion),
                    false,
                ));
                self.recargar_productos(cx);
                self.abrir_nuevo_producto(window, cx);
                self.panel_derecho = PanelDerecho::ConsultaPrecios;
            }
            Err(e) => {
                self.mensaje_estado = Some((
                    format!("No se pudo guardar el producto (¿Código duplicado?): {}", e),
                    true,
                ));
            }
        }
        cx.notify();
    }

    fn agregar_a_consulta(&mut self, producto_id: i64, cx: &mut Context<Self>) {
        if let Some(item) = self
            .items_consulta
            .iter_mut()
            .find(|i| i.producto_id == producto_id)
        {
            item.cantidad += 1;
        } else {
            self.items_consulta.push(ItemConsulta {
                producto_id,
                cantidad: 1,
            });
        }
        self.panel_derecho = PanelDerecho::ConsultaPrecios;
        cx.notify();
    }

    fn cambiar_cantidad_consulta(&mut self, producto_id: i64, delta: i32, cx: &mut Context<Self>) {
        if let Some(pos) = self
            .items_consulta
            .iter()
            .position(|i| i.producto_id == producto_id)
        {
            let nueva = self.items_consulta[pos].cantidad + delta;
            if nueva <= 0 {
                self.items_consulta.remove(pos);
            } else {
                self.items_consulta[pos].cantidad = nueva;
            }
        }
        cx.notify();
    }

    fn descontar_consulta_del_stock(&mut self, cx: &mut Context<Self>) {
        if self.items_consulta.is_empty() {
            return;
        }
        let mut descontados = 0;
        for item in &self.items_consulta {
            if self
                .db
                .ajustar_stock(item.producto_id, -item.cantidad)
                .is_ok()
            {
                descontados += 1;
            }
        }
        self.items_consulta.clear();
        self.recargar_productos(cx);
        self.mensaje_estado = Some((
            format!(
                "Se descontó el stock de {} productos seleccionados en la consulta.",
                descontados
            ),
            false,
        ));
        cx.notify();
    }

    fn exportar_pdf(&mut self, cx: &mut Context<Self>) {
        let output = PathBuf::from("reporte_faltantes_taller.pdf");
        match pdf::generar_pdf_faltantes(&self.productos, output) {
            Ok(ruta) => {
                let abs = std::fs::canonicalize(&ruta).unwrap_or(ruta);
                self.mensaje_estado = Some((
                    format!("PDF de faltantes generado en: {}", abs.display()),
                    false,
                ));
            }
            Err(e) => {
                self.mensaje_estado =
                    Some((format!("Error al generar PDF: {}", e), true));
            }
        }
        cx.notify();
    }

    fn render_kpi_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let total_productos = self.productos.len();
        let total_unidades: i32 = self.productos.iter().map(|p| p.stock).sum();
        let valor_inventario: f64 = self
            .productos
            .iter()
            .map(|p| (p.stock.max(0) as f64) * p.precio)
            .sum();
        let cantidad_faltantes = self.productos.iter().filter(|p| p.es_faltante()).count();
        let sin_stock = self.productos.iter().filter(|p| p.sin_stock()).count();

        let card_bg = cx.theme().secondary;
        let border_col = cx.theme().border;
        let muted_fg = cx.theme().muted_foreground;

        h_flex()
            .w_full()
            .gap_3()
            .child(
                v_flex()
                    .flex_1()
                    .p_3()
                    .rounded(px(8.))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border_col)
                    .child(div().text_xs().text_color(muted_fg).child("ARTÍCULOS REGISTRADOS"))
                    .child(
                        h_flex()
                            .justify_between()
                            .mt_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .child(format!("{} productos", total_productos)),
                            )
                            .child(
                                Tag::secondary()
                                    .small()
                                    .child(format!("{} unid. totales", total_unidades)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .p_3()
                    .rounded(px(8.))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border_col)
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child("VALORIZACIÓN DEL STOCK"),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .mt_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .child(format!("$ {:.2}", valor_inventario)),
                            )
                            .child(Tag::info().small().child("Precio Venta")),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .p_3()
                    .rounded(px(8.))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border_col)
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child("ALERTA DE FALTANTES / REPOSICIÓN"),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .mt_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .child(format!("{} a reponer", cantidad_faltantes)),
                            )
                            .child(if sin_stock > 0 {
                                Tag::danger()
                                    .small()
                                    .child(format!("{} agotados (0)", sin_stock))
                            } else {
                                Tag::success().small().child("Sin agotados")
                            }),
                    ),
            )
    }

    fn render_barra_filtros(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let categorias = self.categorias_disponibles();
        let cat_actual = self.categoria_filtro.clone();
        let solo_faltantes = self.solo_faltantes;

        v_flex()
            .w_full()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        div().flex_1().child(
                            Input::new(&self.search_input)
                                .cleanable(true)
                                .with_size(gpui_component::Size::Medium),
                        ),
                    )
                    .child(
                        Button::new("btn-toggle-faltantes")
                            .label(if solo_faltantes {
                                "Mostrando: Solo Faltantes"
                            } else {
                                "Filtrar: Solo Faltantes"
                            })
                            .when(solo_faltantes, |b| b.danger())
                            .when(!solo_faltantes, |b| b.outline())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.solo_faltantes = !this.solo_faltantes;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("btn-nuevo-prod")
                            .primary()
                            .label("+ Nuevo Producto")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.abrir_nuevo_producto(window, cx);
                            })),
                    )
                    .child(
                        Button::new("btn-export-pdf")
                            .warning()
                            .label("Exportar PDF Faltantes")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.exportar_pdf(cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_1p5()
                    .flex_wrap()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .mr_1()
                            .child("Categorías:"),
                    )
                    .child(
                        Button::new("cat-todas")
                            .xsmall()
                            .label("Todas")
                            .selected(cat_actual.is_none())
                            .when(cat_actual.is_none(), |b| b.primary())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.categoria_filtro = None;
                                cx.notify();
                            })),
                    )
                    .children(categorias.into_iter().enumerate().map(|(idx, cat)| {
                        let seleccionada = cat_actual.as_ref() == Some(&cat);
                        let cat_click = cat.clone();
                        Button::new(("cat-btn", idx))
                            .xsmall()
                            .label(cat)
                            .selected(seleccionada)
                            .when(seleccionada, |b| b.primary())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.categoria_filtro = Some(cat_click.clone());
                                cx.notify();
                            }))
                    })),
            )
    }

    fn render_tabla_productos(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let productos = self.productos_filtrados(cx);
        let border_col = cx.theme().border;
        let header_bg = cx.theme().secondary;
        let muted_fg = cx.theme().muted_foreground;

        v_flex()
            .flex_1()
            .h_full()
            .border_1()
            .border_color(border_col)
            .rounded(px(8.))
            .overflow_hidden()
            // Encabezado de tabla
            .child(
                h_flex()
                    .w_full()
                    .px_3()
                    .py_2()
                    .bg(header_bg)
                    .border_b_1()
                    .border_color(border_col)
                    .text_xs()
                    .font_semibold()
                    .text_color(muted_fg)
                    .child(div().w(px(72.)).child("CÓDIGO"))
                    .child(div().flex_1().child("PRODUCTO / DESCRIPCIÓN"))
                    .child(div().w(px(95.)).child("CATEGORÍA"))
                    .child(div().w(px(85.)).child("UBICACIÓN"))
                    .child(div().w(px(88.)).child("PRECIO UNIT."))
                    .child(div().w(px(110.)).child("STOCK / ESTADO"))
                    .child(div().w(px(185.)).child("ACCIONES RÁPIDAS")),
            )
            // Cuerpo scrollable
            .child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .overflow_y_scrollbar()
                    .children(if productos.is_empty() {
                        vec![
                            v_flex()
                                .w_full()
                                .p_8()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(muted_fg)
                                .child("No hay productos que coincidan con la búsqueda o filtro actual.")
                                .into_any_element(),
                        ]
                    } else {
                        productos
                            .into_iter()
                            .map(|prod| {
                                let id = prod.id;
                                let prod_para_editar = prod.clone();
                                let es_faltante = prod.es_faltante();
                                let sin_stock = prod.sin_stock();
                                let en_consulta = self
                                    .items_consulta
                                    .iter()
                                    .any(|i| i.producto_id == prod.id);

                                h_flex()
                                    .w_full()
                                    .px_3()
                                    .py_2()
                                    .border_b_1()
                                    .border_color(border_col)
                                    .text_sm()
                                    .when(sin_stock, |row| row.bg(rgb(0x3b1219)))
                                    .when(!sin_stock && es_faltante, |row| row.bg(rgb(0x332711)))
                                    .child(
                                        div()
                                            .w(px(72.))
                                            .font_semibold()
                                            .child(prod.codigo.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .pr_2()
                                            .font_medium()
                                            .child(prod.nombre.clone()),
                                    )
                                    .child(
                                        div().w(px(95.)).child(
                                            Tag::secondary().small().child(prod.categoria.clone()),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .w(px(85.))
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(prod.ubicacion.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(88.))
                                            .font_semibold()
                                            .child(format!("$ {:.2}", prod.precio)),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(110.))
                                            .gap_1()
                                            .child(if sin_stock {
                                                Tag::danger()
                                                    .small()
                                                    .child(format!("0 / mín {}", prod.stock_minimo))
                                            } else if es_faltante {
                                                Tag::warning().small().child(format!(
                                                    "{} / mín {}",
                                                    prod.stock, prod.stock_minimo
                                                ))
                                            } else {
                                                Tag::success().small().child(format!(
                                                    "{} (mín {})",
                                                    prod.stock, prod.stock_minimo
                                                ))
                                            }),
                                    )
                                    .child(
                                        h_flex()
                                            .w(px(185.))
                                            .gap_1()
                                            .child(
                                                Button::new(("stock-dec", id as usize))
                                                    .xsmall()
                                                    .outline()
                                                    .label("-1")
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let _ = this.db.ajustar_stock(id, -1);
                                                        this.recargar_productos(cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new(("stock-inc", id as usize))
                                                    .xsmall()
                                                    .outline()
                                                    .label("+1")
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let _ = this.db.ajustar_stock(id, 1);
                                                        this.recargar_productos(cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new(("add-quote", id as usize))
                                                    .xsmall()
                                                    .when(en_consulta, |b| b.success())
                                                    .when(!en_consulta, |b| b.primary())
                                                    .label(if en_consulta {
                                                        "+ Cotizar"
                                                    } else {
                                                        "Cotizar"
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.agregar_a_consulta(id, cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new(("edit-prod", id as usize))
                                                    .xsmall()
                                                    .ghost()
                                                    .label("Editar")
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.abrir_editar_producto(
                                                                &prod_para_editar,
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    )),
                                            ),
                                    )
                                    .into_any_element()
                            })
                            .collect()
                    }),
            )
    }

    fn render_panel_consulta(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let border_col = cx.theme().border;
        let muted_fg = cx.theme().muted_foreground;

        let mut total_general = 0.0_f64;
        let mut filas_consulta = Vec::new();

        for item in &self.items_consulta {
            if let Some(prod) = self.productos.iter().find(|p| p.id == item.producto_id) {
                let subtotal = (item.cantidad as f64) * prod.precio;
                total_general += subtotal;
                let pid = prod.id;
                let cant = item.cantidad;
                let supera_stock = cant > prod.stock;

                filas_consulta.push(
                    v_flex()
                        .w_full()
                        .p_2p5()
                        .rounded(px(6.))
                        .bg(cx.theme().background)
                        .border_1()
                        .border_color(border_col)
                        .gap_1()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_bold()
                                        .child(format!("[{}] {}", prod.codigo, prod.nombre)),
                                ),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .child(format!(
                                            "$ {:.2} c/u  (Disp: {})",
                                            prod.precio, prod.stock
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .items_center()
                                        .child(
                                            Button::new(("q-dec", pid as usize))
                                                .xsmall()
                                                .outline()
                                                .label("-")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.cambiar_cantidad_consulta(pid, -1, cx);
                                                })),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .text_xs()
                                                .font_bold()
                                                .child(format!("x{}", cant)),
                                        )
                                        .child(
                                            Button::new(("q-inc", pid as usize))
                                                .xsmall()
                                                .outline()
                                                .label("+")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.cambiar_cantidad_consulta(pid, 1, cx);
                                                })),
                                        )
                                        .child(
                                            div()
                                                .ml_2()
                                                .text_sm()
                                                .font_bold()
                                                .child(format!("$ {:.2}", subtotal)),
                                        ),
                                ),
                        )
                        .when(supera_stock, |el| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().danger)
                                    .child("Atención: La cantidad supera el stock disponible"),
                            )
                        })
                        .into_any_element(),
                );
            }
        }

        v_flex()
            .w_full()
            .h_full()
            .justify_between()
            .gap_3()
            .child(
                v_flex()
                    .gap_2()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_sm()
                            .font_bold()
                            .child("Consulta de Precios y Presupuesto Rápido"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted_fg)
                            .child("Pulsa 'Cotizar' en cualquier producto de la tabla para armar una consulta de precios o salida de taller."),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_2()
                            .mt_2()
                            .overflow_y_scrollbar()
                            .children(if filas_consulta.is_empty() {
                                vec![
                                    div()
                                        .p_6()
                                        .text_xs()
                                        .text_color(muted_fg)
                                        .child("Aún no has seleccionado productos para cotizar.")
                                        .into_any_element(),
                                ]
                            } else {
                                filas_consulta
                            }),
                    ),
            )
            .child(
                v_flex()
                    .pt_3()
                    .border_t_1()
                    .border_color(border_col)
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .child(div().text_sm().font_semibold().child("TOTAL SELECCIONADO:"))
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .child(format!("$ {:.2}", total_general)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("btn-limpiar-consulta")
                                    .small()
                                    .outline()
                                    .label("Limpiar")
                                    .disabled(self.items_consulta.is_empty())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.items_consulta.clear();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-descontar-stock")
                                    .small()
                                    .primary()
                                    .label("Confirmar Salida y Descontar Stock")
                                    .disabled(self.items_consulta.is_empty())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.descontar_consulta_del_stock(cx);
                                    })),
                            ),
                    ),
            )
    }

    fn render_panel_formulario(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let editando = self.editando_id;
        let muted_fg = cx.theme().muted_foreground;

        let campo = |etiqueta: &'static str, state: &Entity<InputState>| {
            v_flex()
                .gap_1()
                .child(div().text_xs().font_semibold().text_color(muted_fg).child(etiqueta))
                .child(Input::new(state).small())
        };

        v_flex()
            .w_full()
            .h_full()
            .justify_between()
            .gap_3()
            .child(
                v_flex()
                    .gap_2p5()
                    .child(
                        div().text_sm().font_bold().child(if editando.is_some() {
                            "Editar Producto del Taller"
                        } else {
                            "Registrar Nuevo Producto"
                        }),
                    )
                    .child(campo("CÓDIGO / SKU *", &self.input_codigo))
                    .child(campo("NOMBRE / DESCRIPCIÓN *", &self.input_nombre))
                    .child(campo("CATEGORÍA", &self.input_categoria))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(div().flex_1().child(campo("PRECIO ($)", &self.input_precio)))
                            .child(
                                div()
                                    .flex_1()
                                    .child(campo("UBICACIÓN / ESTANTE", &self.input_ubicacion)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(div().flex_1().child(campo("STOCK ACTUAL", &self.input_stock)))
                            .child(
                                div()
                                    .flex_1()
                                    .child(campo("STOCK MÍNIMO (ALERTA)", &self.input_stock_min)),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("btn-cancelar-form")
                                    .small()
                                    .outline()
                                    .label("Cancelar")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.panel_derecho = PanelDerecho::ConsultaPrecios;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("btn-guardar-form")
                                    .small()
                                    .primary()
                                    .label(if editando.is_some() {
                                        "Guardar Cambios"
                                    } else {
                                        "Crear Producto"
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.guardar_formulario(window, cx);
                                    })),
                            ),
                    )
                    .when_some(editando, |el, id_eliminar| {
                        el.child(
                            Button::new("btn-eliminar-prod")
                                .small()
                                .danger()
                                .label("Eliminar Producto Definitivamente")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.db.eliminar_producto(id_eliminar);
                                    this.editando_id = None;
                                    this.panel_derecho = PanelDerecho::ConsultaPrecios;
                                    this.mensaje_estado = Some((
                                        "Producto eliminado del inventario.".to_string(),
                                        false,
                                    ));
                                    this.recargar_productos(cx);
                                })),
                        )
                    }),
            )
    }
}

impl Render for InventarioApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().is_dark();
        let bg_main = cx.theme().background;
        let fg_main = cx.theme().foreground;
        let border_col = cx.theme().border;
        let panel_bg = cx.theme().secondary;
        let font_px = cx.theme().font_size.as_f32() as i32;

        v_flex()
            .size_full()
            .bg(bg_main)
            .text_color(fg_main)
            // Barra de título de la ventana (Permite arrastrar, minimizar, maximizar/restaurar y cerrar)
            .child(
                TitleBar::new().child(
                    h_flex()
                        .w_full()
                        .pr_2()
                        .justify_between()
                        .items_center()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_bold()
                                        .child("INVENTARIO DE TALLER"),
                                )
                                .child(Tag::primary().small().child("Rust + GPUI + SQLite")),
                        )
                        .child(
                            h_flex()
                                .gap_1p5()
                                .items_center()
                                .child(
                                    Button::new("zoom-out")
                                        .xsmall()
                                        .outline()
                                        .label("A-")
                                        .on_click(cx.listener(|_, _, window, cx| {
                                            let actual = cx.theme().font_size.as_f32();
                                            let nuevo = (actual - 1.0).max(10.0);
                                            Theme::global_mut(cx).font_size = px(nuevo);
                                            window.refresh();
                                        })),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .px_1()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(format!("{}px", font_px)),
                                )
                                .child(
                                    Button::new("zoom-in")
                                        .xsmall()
                                        .outline()
                                        .label("A+")
                                        .on_click(cx.listener(|_, _, window, cx| {
                                            let actual = cx.theme().font_size.as_f32();
                                            let nuevo = (actual + 1.0).min(20.0);
                                            Theme::global_mut(cx).font_size = px(nuevo);
                                            window.refresh();
                                        })),
                                )
                                .child(
                                    Button::new("tab-consulta")
                                        .xsmall()
                                        .selected(
                                            self.panel_derecho == PanelDerecho::ConsultaPrecios,
                                        )
                                        .label(format!(
                                            "Cotizador ({})",
                                            self.items_consulta.len()
                                        ))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.panel_derecho = PanelDerecho::ConsultaPrecios;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("tab-form")
                                        .xsmall()
                                        .selected(
                                            self.panel_derecho == PanelDerecho::FormularioProducto,
                                        )
                                        .label("ABM Producto")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.panel_derecho = PanelDerecho::FormularioProducto;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("btn-theme-toggle")
                                        .xsmall()
                                        .outline()
                                        .label(if is_dark { "Claro" } else { "Oscuro" })
                                        .on_click(cx.listener(|_, _, window, cx| {
                                            let next = if cx.theme().is_dark() {
                                                ThemeMode::Light
                                            } else {
                                                ThemeMode::Dark
                                            };
                                            let current_font = cx.theme().font_size;
                                            Theme::change(next, Some(window), cx);
                                            Theme::global_mut(cx).font_size = current_font;
                                        })),
                                ),
                        ),
                ),
            )
            // Contenido principal con margen compacto
            .child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .p_2p5()
                    .gap_2p5()
                    .overflow_hidden()
                    // Tarjetas KPI
                    .child(self.render_kpi_bar(cx))
                    // Buscador y filtros por categoría
                    .child(self.render_barra_filtros(cx))
                    // Cuerpo central dividido: Tabla a la izquierda + Panel interactivo a la derecha
                    .child(
                        h_flex()
                            .flex_1()
                            .w_full()
                            .gap_2p5()
                            .overflow_hidden()
                            .child(self.render_tabla_productos(cx))
                            .child(
                                v_flex()
                                    .w(px(290.))
                                    .h_full()
                                    .p_2p5()
                                    .rounded(px(8.))
                                    .bg(panel_bg)
                                    .border_1()
                                    .border_color(border_col)
                                    .child(match self.panel_derecho {
                                        PanelDerecho::ConsultaPrecios => {
                                            self.render_panel_consulta(cx).into_any_element()
                                        }
                                        PanelDerecho::FormularioProducto => {
                                            self.render_panel_formulario(cx).into_any_element()
                                        }
                                    }),
                            ),
                    )
                    // Barra de Estado inferior
                    .when_some(self.mensaje_estado.clone(), |el, (msg, es_error)| {
                        el.child(
                            h_flex()
                                .w_full()
                                .px_2p5()
                                .py_1()
                                .rounded(px(6.))
                                .border_1()
                                .border_color(border_col)
                                .bg(if es_error {
                                    gpui::Hsla::from(rgb(0x451a1a))
                                } else {
                                    panel_bg
                                })
                                .justify_between()
                                .child(div().text_xs().font_medium().child(SharedString::from(msg))),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_y_pdf_faltantes() {
        let db_path = std::env::temp_dir().join("test_inventario_taller.db");
        let _ = std::fs::remove_file(&db_path);
        let db = Database::new(db_path.clone()).expect("DB init ok");
        let productos = db.listar_productos().expect("Listar productos ok");
        assert!(!productos.is_empty(), "El seed debe cargar productos iniciales");

        let faltantes: Vec<_> = productos.iter().filter(|p| p.es_faltante()).collect();
        assert!(!faltantes.is_empty(), "Debe haber productos faltantes de ejemplo");

        let pdf_path = PathBuf::from("reporte_faltantes_taller.pdf");
        let generado = pdf::generar_pdf_faltantes(&productos, pdf_path).expect("PDF generado ok");
        assert!(generado.exists(), "El archivo PDF debe existir en disco");
        let metadata = std::fs::metadata(&generado).unwrap();
        assert!(metadata.len() > 500, "El PDF debe tener contenido válido");
        let _ = std::fs::remove_file(&db_path);
    }
}

fn main() {
    // En monitores Linux X11 (como 1366x768), GPUI calcula un factor de escala RandR alto (ej. 1.75x o 2.0x)
    // según los milímetros físicos del monitor, multiplicando todas las dimensiones y letras al doble.
    // Fijamos GPUI_X11_SCALE_FACTOR=1.0 por defecto para usar píxeles reales 1:1.
    if std::env::var("GPUI_X11_SCALE_FACTOR").is_err() {
        unsafe {
            std::env::set_var("GPUI_X11_SCALE_FACTOR", "1.0");
        }
    }

    let app = Application::new();

    app.run(move |cx| {
        gpui_component::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        // 1. Tamaño base de letra y escala de toda la UI
        Theme::global_mut(cx).font_size = px(13.0);
        Theme::global_mut(cx).mono_font_size = px(12.0);

        // 2. Tamaño de la ventana (1120x640 entra holgada en tu pantalla de 1366x768 con escala 1:1)
        let bounds = Bounds::centered(None, size(px(1120.), px(640.)), cx);

        cx.spawn(async move |cx| {
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Inventario de Taller".into()),
                        ..TitleBar::title_bar_options()
                    }),
                    window_min_size: Some(size(px(800.), px(500.))),
                    window_decorations: Some(WindowDecorations::Server),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(|cx| InventarioApp::new(window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )?;
            Ok::<_, anyhow::Error>(())
        })
        .detach();
    });
}
